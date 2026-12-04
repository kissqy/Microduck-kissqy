//! The page's WebSocket: the handshake, the driving intents, and the state fan-out.
//!
//! `drive` and `head` are the only messages handled here that move the robot. Both are clamped
//! at this boundary and both are rate-limited per session, because the page's joystick can fire
//! faster than the link and the trained envelope is narrower than what a thumb can ask for.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::{
    extract::{
        ConnectInfo, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use duck_ipc_proto as proto;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use tokio::sync::{broadcast::error::RecvError, mpsc};

use crate::App;
use crate::actions;
use crate::pairing::Outcome;
use crate::session::{Outbound, Role, Session, now_ms};

const VX_MIN: f64 = -0.25;
const VX_MAX: f64 = 0.35;
const VYAW_MAX: f64 = 0.8;
const HEAD_MAX: f64 = 1.2;
/// `DRIVE_HZ_MAX` / `HEAD_HZ_MAX` is 50, so a frame inside 20 ms of the last one is this much
/// of the same intent and is dropped.
const MIN_PERIOD_MS: u64 = 20;

pub async fn upgrade(
    ws: WebSocketUpgrade,
    State(app): State<Arc<App>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
) -> Response {
    ws.on_upgrade(move |socket| handle(socket, app, peer.ip().to_string()))
}

async fn handle(socket: WebSocket, app: Arc<App>, ip: String) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut outbound) = mpsc::channel(64);
    let session = app.sessions.create(ip, tx);
    let mut states = app.bridge.subscribe();

    // Commands run on their own task, one at a time, so an 8-second `rebootMotors` neither
    // blocks the state stream nor lets the next command overtake it. Python got the same
    // serialisation from giving every connection its own thread.
    let (commands, mut command_rx) = mpsc::channel::<Value>(16);
    {
        let app = Arc::clone(&app);
        let session = Arc::clone(&session);
        tokio::spawn(async move {
            while let Some(msg) = command_rx.recv().await {
                command(&app, &session, &msg).await;
            }
        });
    }

    loop {
        tokio::select! {
            incoming = stream.next() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {
                        // Python refreshes this before it parses: a client sending garbage is
                        // still a live client, and the session timeout is about liveness.
                        session.touch_rx();
                        if let Some(reply) = on_text(&app, &session, &commands, &text) {
                            if sink.send(Message::Text(reply.into())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Some(Ok(Message::Ping(payload))) => {
                        if sink.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
            frame = states.recv() => {
                match frame {
                    Ok(text) => {
                        // The page paints nothing useful from state until `hello` has told it
                        // which role it holds.
                        if session.ready() && sink.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    // A slow phone misses frames; the next one is complete and current.
                    Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => break,
                }
            }
            out = outbound.recv() => {
                match out {
                    Some(Outbound::Text(text)) => {
                        if sink.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    Some(Outbound::Close) => {
                        let _ = sink.send(Message::Close(None)).await;
                        break;
                    }
                    None => break,
                }
            }
        }
    }

    let was_driver = session.role() == Role::Driver;
    session.mark_closed();
    if app.sessions.remove(&session) {
        tracing::info!("驾驶会话结束，已归零");
        app.bridge.safe_stop().await;
    }
    if was_driver {
        app.director.note_input();
        app.director.on_event("driver_end", None);
    }
}

/// One inbound text frame. Returns a direct reply, or `None` when the answer (if any) is queued
/// through the session or there is nothing to say.
fn on_text(
    app: &App,
    session: &Arc<Session>,
    commands: &mpsc::Sender<Value>,
    text: &str,
) -> Option<String> {
    let Ok(msg) = serde_json::from_str::<Value>(text) else {
        return Some(json!({ "t": "error", "reason": "bad_json" }).to_string());
    };
    let kind = msg.get("t").and_then(Value::as_str).map(str::to_string);

    match kind.as_deref() {
        Some("hello") => Some(hello(app, session, &msg)),
        // Everything except `hello` needs a paired session, including `ping` — the Python
        // bridge checks `ready` before it looks at the message kind.
        _ if !session.ready() => Some(json!({ "t": "error", "reason": "not_paired" }).to_string()),
        Some("ping") => Some(json!({ "t": "pong", "ts": now_ts() }).to_string()),
        Some("drive") => {
            drive(app, session, &msg);
            None
        }
        Some("head") => {
            head(app, session, &msg);
            None
        }
        Some("takeover") => {
            takeover(app, session);
            None
        }
        Some("cmd") => {
            if commands.try_send(msg).is_err() {
                tracing::debug!(session = session.id, "命令队列已满，丢弃一条命令");
            }
            None
        }
        // Unknown kinds are dropped, exactly as the Python bridge drops an unknown `t`.
        _ => None,
    }
}

fn hello(app: &App, session: &Arc<Session>, msg: &Value) -> String {
    let count = session.bump_hello();
    match app.pairing.verify(session.ip(), msg.get("token")) {
        Outcome::Ok => {}
        Outcome::NeedToken => {
            return hello_refused(
                session,
                count,
                json!({ "reason": "need_token", "remaining": 5 }),
            );
        }
        Outcome::BadToken { remaining } => {
            return hello_refused(
                session,
                count,
                json!({ "reason": "bad_token", "remaining": remaining }),
            );
        }
        Outcome::Locked { .. } => {
            let retry = (app.pairing.locked_for(session.ip()) * 10.0).round() / 10.0;
            return hello_refused(
                session,
                count,
                json!({ "reason": "locked", "retryAfter": retry }),
            );
        }
    }

    let name = msg
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("手机")
        .chars()
        .take(40)
        .collect::<String>();
    session.set_name(name.clone());

    let was = session.role();
    let role = app.sessions.claim(session);
    session.set_ready();
    let reply = json!({
        "t": "hello",
        "ok": true,
        "role": role.as_str(),
        "name": session.name(),
        "driver": app.sessions.driver_name(),
        "paddCanStop": app.bridge.padd_can_stop(),
        "audio": app.audio.snapshot(),
        "clamp": { "vx": [VX_MIN, VX_MAX], "vyaw": [-VYAW_MAX, VYAW_MAX] },
    })
    .to_string();

    if role == Role::Driver && was != Role::Driver {
        // Takeover defaults dynamic sound on; the page can turn it off.
        app.bridge.set_dynamic_sound(true);
        app.director.on_event("driver_start", None);
    }
    // Python sends the current state right after `hello` so the first paint is filled in
    // without waiting for the next 20 Hz frame.
    session.send_text(app.bridge.snapshot());
    reply
}

/// A refused handshake, plus the Python rule that eight attempts close the socket.
fn hello_refused(session: &Session, count: u32, detail: Value) -> String {
    let mut payload = json!({ "t": "hello", "ok": false });
    if let (Some(base), Some(extra)) = (payload.as_object_mut(), detail.as_object()) {
        for (key, value) in extra {
            base.insert(key.clone(), value.clone());
        }
    }
    if count >= 8 {
        session.request_close();
    }
    payload.to_string()
}

fn drive(app: &App, session: &Arc<Session>, msg: &Value) {
    if session.role() != Role::Driver {
        return;
    }
    if app.bridge.readonly() {
        // robotd has said it will refuse; sending anyway is 20 Hz of noise on a socket that
        // also carries the health poll.
        return;
    }
    let (vx, vyaw) = clamp_twist(as_float(msg.get("vx")), as_float(msg.get("vyaw")));
    let now = now_ms();
    let nonzero = vx != 0.0 || vyaw != 0.0;
    if nonzero && now.saturating_sub(session.last_drive()) < MIN_PERIOD_MS {
        return;
    }
    session.set_last_drive(now);
    app.watchdog.mark_drive();
    session.set_driving(nonzero);
    app.director.note_input();
    app.bridge.drive(vx, vyaw);
}

fn head(app: &App, session: &Arc<Session>, msg: &Value) {
    if session.role() != Role::Driver || app.bridge.readonly() {
        return;
    }
    let values = clamp_head([
        as_float(msg.get("neck_pitch")),
        as_float(msg.get("head_pitch")),
        as_float(msg.get("head_yaw")),
        as_float(msg.get("head_roll")),
    ]);
    let now = now_ms();
    let nonzero = values.iter().any(|v| v.abs() > 1e-6);
    if nonzero && now.saturating_sub(session.last_head()) < MIN_PERIOD_MS {
        return;
    }
    session.set_last_head(now);
    app.director.note_input();
    app.bridge.head(values[0], values[1], values[2], values[3]);
    app.watchdog.mark_head(nonzero);
}

fn takeover(app: &App, session: &Arc<Session>) {
    let was = session.role();
    app.director.note_input();
    // The old driver's head pose is an absolute intent that outlives it; returning the head to
    // neutral is part of handing over.
    app.bridge.head_neutral();
    app.bridge.release_wheee();
    app.sessions.promote(session);
    if was != Role::Driver {
        // A fresh takeover is the documented default-on moment.
        app.bridge.set_dynamic_sound(true);
        app.director.on_event("driver_start", None);
    }
    app.sessions
        .broadcast(&json!({ "t": "state_owner", "driver": session.name() }).to_string());
}

/// One `cmd`, run off the connection loop so the state stream keeps flowing.
async fn command(app: &App, session: &Arc<Session>, msg: &Value) {
    let id = msg.get("id").cloned().unwrap_or(Value::Null);
    let name = msg
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();

    // Read-only data, before the role check: another device driving should still see the bar.
    if name == "policies" {
        let mut payload = app
            .policies
            .get(&app.bridge, truthy(msg.get("fresh")))
            .await;
        payload["t"] = json!("policies");
        session.send_text(payload.to_string());
        return;
    }
    if name == "audioConfig" {
        session.send_text(
            json!({ "t": "audioConfig", "ok": true, "config": app.audio.snapshot() }).to_string(),
        );
        return;
    }

    if session.role() != Role::Driver {
        send_ack(
            session,
            &id,
            false,
            &name,
            Some("readonly".into()),
            json!({}),
        );
        return;
    }
    app.director.note_input();

    match name.as_str() {
        "setAudioConfig" => {
            let Some(patch) = msg.get("patch") else {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some("patch 必须是对象".into()),
                    json!({}),
                );
                return;
            };
            if !patch.is_object() {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some("patch 必须是对象".into()),
                    json!({}),
                );
                return;
            }
            match app.audio.update(patch) {
                Err(reason) => send_ack(session, &id, false, &name, Some(reason), json!({})),
                Ok(config) => {
                    app.sessions
                        .broadcast(&json!({ "t": "audioConfig", "config": config }).to_string());
                    send_ack(session, &id, true, &name, None, json!({ "config": config }));
                }
            }
        }
        "resetAudioConfig" => {
            let config = app.audio.reset();
            app.sessions
                .broadcast(&json!({ "t": "audioConfig", "config": config }).to_string());
            send_ack(session, &id, true, &name, None, json!({ "config": config }));
        }
        "dynamicSound" => {
            let Some(on) = msg.get("on").and_then(Value::as_bool) else {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some("on 必须是布尔值".into()),
                    json!({}),
                );
                return;
            };
            let enabled = app.bridge.set_dynamic_sound(on);
            app.director.note_input();
            send_ack(
                session,
                &id,
                true,
                &name,
                None,
                json!({ "enabled": enabled }),
            );
        }
        "action" => {
            let action = msg
                .get("action")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if !actions::is_action(&action) {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some(format!("不支持的动作：{action}")),
                    json!({}),
                );
                return;
            }
            app.director.note_manual();
            match app.bridge.action(Some(action.clone()), false, true).await {
                Err(e) => send_ack(session, &id, false, &name, Some(e), json!({})),
                Ok(value) => {
                    let ok = accepted(&value);
                    let reason = reason(&value);
                    let sound = value.get("sound").and_then(Value::as_bool).unwrap_or(false);
                    send_ack(
                        session,
                        &id,
                        ok,
                        &name,
                        reason,
                        json!({ "action": action, "sound": sound }),
                    );
                }
            }
        }
        "cancelAction" => {
            let result = app.bridge.action(None, false, true).await;
            finish(app, session, &id, &name, result, false, json!({}));
        }
        "init" => {
            let result = app.bridge.init().await;
            finish(app, session, &id, &name, result, true, json!({}));
        }
        "enable" => {
            let on = msg.get("on").and_then(Value::as_bool).unwrap_or(false);
            match app.bridge.enable(on).await {
                Err(e) => send_ack(session, &id, false, &name, Some(e), json!({})),
                Ok(value) => {
                    let ok = accepted(&value);
                    // The director speaks before the ack so the page's toast and the beep are
                    // one event.
                    app.director
                        .on_event(if ok { "enable" } else { "refusal" }, Some(on));
                    send_ack(session, &id, ok, &name, reason(&value), json!({}));
                    session.send_text(app.bridge.snapshot());
                }
            }
        }
        "stop" => {
            session.set_driving(false);
            let result = app.bridge.stop().await;
            app.bridge.head_neutral();
            finish(app, session, &id, &name, result, true, json!({}));
        }
        "relax" => {
            if msg.get("confirm").and_then(Value::as_str) != Some("RELAX") {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some("需要确认".into()),
                    json!({}),
                );
                return;
            }
            session.set_driving(false);
            let result = app.bridge.relax().await;
            finish(app, session, &id, &name, result, true, json!({}));
        }
        "rebootMotors" => {
            session.set_driving(false);
            let result = app.bridge.reboot_motors().await;
            finish(app, session, &id, &name, result, true, json!({}));
        }
        "shutdown" => {
            if msg.get("confirm").and_then(Value::as_str) != Some("SHUTDOWN") {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some("需要确认".into()),
                    json!({}),
                );
                return;
            }
            session.set_driving(false);
            let result = app.bridge.shutdown().await;
            finish(app, session, &id, &name, result, false, json!({}));
        }
        "sound" => {
            let tag = msg.get("tag").and_then(Value::as_str).unwrap_or("");
            let Some(tag) = crate::bridge::sound_tag(tag) else {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some(format!("不支持的声音：{tag}")),
                    json!({}),
                );
                return;
            };
            // `hold` is only meaningful for the held ride; elsewhere it is ignored rather than
            // refused, because the page sends it for every tag.
            let hold = if tag == proto::SoundTag::Wheee {
                msg.get("hold").and_then(Value::as_bool)
            } else {
                None
            };
            app.director.note_manual();
            let result = app.bridge.sound(tag, hold).await;
            finish(app, session, &id, &name, result, false, json!({}));
        }
        "volume" => {
            let level = msg.get("level").filter(|v| !v.is_null());
            let result = app.volume.set(level).await;
            let ok = accepted(&result);
            let reason = reason(&result);
            let extra = pick(&result, &["volume", "muted", "saved", "message"]);
            send_ack(session, &id, ok, &name, reason, extra);
        }
        "policyDo" => {
            let skill = msg
                .get("skill")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            session.set_driving(false);
            match app.policies.run_skill(&app.bridge, &skill).await {
                Err(e) => send_ack(session, &id, false, &name, Some(e), json!({})),
                Ok(value) => {
                    let ok = accepted(&value);
                    if !ok {
                        app.director.on_event("refusal", None);
                    }
                    let reason = reason(&value);
                    let policies = app.policies.get(&app.bridge, false).await;
                    send_ack(
                        session,
                        &id,
                        ok,
                        &name,
                        reason,
                        json!({ "skill": skill, "policies": policies }),
                    );
                }
            }
        }
        "padd" => {
            if msg.get("action").and_then(Value::as_str) != Some("stop") {
                send_ack(
                    session,
                    &id,
                    false,
                    &name,
                    Some("不支持的动作".into()),
                    json!({}),
                );
                return;
            }
            let (ok, reason) = app.bridge.stop_padd().await;
            send_ack(
                session,
                &id,
                ok,
                &name,
                if reason.is_empty() {
                    None
                } else {
                    Some(reason)
                },
                json!({ "padd": app.bridge.padd() }),
            );
        }
        _ => send_ack(
            session,
            &id,
            false,
            &name,
            Some("未知命令".into()),
            json!({}),
        ),
    }
}

fn send_ack(
    session: &Session,
    id: &Value,
    ok: bool,
    name: &str,
    reason: Option<String>,
    extra: Value,
) {
    let mut payload = json!({
        "t": "ack",
        "id": id,
        "ok": ok,
        "name": name,
        "reason": reason,
    });
    if let (Some(base), Some(extra)) = (payload.as_object_mut(), extra.as_object()) {
        for (key, value) in extra {
            base.insert(key.clone(), value.clone());
        }
    }
    session.send_text(payload.to_string());
}

/// The generic answer for a call whose only fields are `accepted` and `reason`. `state` is the
/// Python hook that re-sends a frame after a command that changes what the robot is doing.
fn finish(
    app: &App,
    session: &Session,
    id: &Value,
    name: &str,
    result: Result<Value, String>,
    state: bool,
    extra: Value,
) {
    match result {
        Err(e) => send_ack(session, id, false, name, Some(e), extra),
        Ok(value) => {
            send_ack(session, id, accepted(&value), name, reason(&value), extra);
            if state {
                session.send_text(app.bridge.snapshot());
            }
        }
    }
}

fn accepted(value: &Value) -> bool {
    value
        .get("accepted")
        .and_then(Value::as_bool)
        .unwrap_or(true)
}

fn reason(value: &Value) -> Option<String> {
    value
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_string)
}

fn pick(value: &Value, keys: &[&str]) -> Value {
    let mut out = serde_json::Map::new();
    if let Some(object) = value.as_object() {
        for key in keys {
            if let Some(item) = object.get(*key) {
                out.insert((*key).to_string(), item.clone());
            }
        }
    }
    Value::Object(out)
}

/// JSON truthiness, matching what `bool(msg.get("fresh"))` accepts in Python.
fn truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(on)) => *on,
        Some(Value::Number(n)) => n.as_f64().map(|v| v != 0.0).unwrap_or(false),
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Array(items)) => !items.is_empty(),
        Some(Value::Object(object)) => !object.is_empty(),
    }
}

/// A JSON number, or zero. Booleans and strings are not numbers here, and a non-finite value
/// would poison the clamp rather than be clamped by it.
fn as_float(value: Option<&Value>) -> f64 {
    value
        .and_then(Value::as_f64)
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

pub(crate) fn clamp_twist(vx: f64, vyaw: f64) -> (f64, f64) {
    (vx.clamp(VX_MIN, VX_MAX), vyaw.clamp(-VYAW_MAX, VYAW_MAX))
}

pub(crate) fn clamp_head(values: [f64; 4]) -> [f64; 4] {
    values.map(|v| v.clamp(-HEAD_MAX, HEAD_MAX))
}

fn now_ts() -> f64 {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    (d.as_secs_f64() * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn app(auth: bool) -> App {
        let bridge = Arc::new(crate::bridge::Bridge::new(
            true,
            PathBuf::from("/nonexistent/robotd.sock"),
        ));
        let sessions = Arc::new(crate::session::Sessions::new());
        let audio = Arc::new(crate::audio_settings::AudioSettings::new(None));
        let director = Arc::new(crate::audio_director::Director::new(
            Arc::clone(&bridge),
            Arc::clone(&sessions),
            Arc::clone(&audio),
        ));
        App {
            bridge,
            sessions,
            watchdog: Arc::new(crate::watchdog::Watchdog::new()),
            policies: crate::policies::Policies::new(),
            volume: crate::volume::Volume::new(),
            audio,
            director,
            pairing: Arc::new(crate::pairing::Pairing::new(
                Some(PathBuf::from("/tmp/duckwebd-test-token")),
                auth,
            )),
            static_dir: PathBuf::from("static"),
            padd_control: true,
        }
    }

    fn session(app: &App) -> Arc<Session> {
        let (tx, _rx) = mpsc::channel(8);
        app.sessions.create("10.0.0.2".into(), tx)
    }

    /// `on_text` with a throwaway command queue: these tests never send `cmd`.
    fn text(app: &App, session: &Arc<Session>, body: &str) -> Option<String> {
        let (commands, _rx) = mpsc::channel(8);
        on_text(app, session, &commands, body)
    }

    #[test]
    fn hello_without_auth_is_accepted_and_unlocks_the_session() {
        let app = app(false);
        let session = session(&app);
        let reply = text(&app, &session, r#"{"t":"hello","name":"dillon"}"#).unwrap();
        assert!(reply.contains("\"ok\":true"), "{reply}");
        assert!(reply.contains("\"role\":\"driver\""), "{reply}");
        assert!(session.ready());
    }

    #[test]
    fn the_first_hello_drives_and_the_second_watches() {
        let app = app(false);
        let first = session(&app);
        let second = session(&app);
        let one = text(&app, &first, r#"{"t":"hello","name":"Mate"}"#).unwrap();
        let two = text(&app, &second, r#"{"t":"hello","name":"iPad"}"#).unwrap();
        assert!(one.contains("\"driver\""), "{one}");
        assert!(two.contains("\"readonly\""), "{two}");
        assert_eq!(app.sessions.driver_name(), "Mate");
    }

    #[test]
    fn anything_before_hello_is_refused() {
        let app = app(false);
        let session = session(&app);
        let reply = text(&app, &session, r#"{"t":"ping"}"#).unwrap();
        assert!(reply.contains("not_paired"), "{reply}");
        assert!(!session.ready());
    }

    #[test]
    fn ping_after_hello_is_a_pong() {
        let app = app(false);
        let session = session(&app);
        session.set_ready();
        let reply = text(&app, &session, r#"{"t":"ping"}"#).unwrap();
        assert!(reply.contains("\"pong\""), "{reply}");
    }

    #[test]
    fn bad_json_is_answered_not_dropped() {
        let app = app(false);
        let session = session(&app);
        let reply = text(&app, &session, "not json").unwrap();
        assert!(reply.contains("bad_json"), "{reply}");
    }

    #[test]
    fn auth_on_without_a_token_asks_for_one() {
        let app = app(true);
        let session = session(&app);
        let reply = text(&app, &session, r#"{"t":"hello"}"#).unwrap();
        assert!(reply.contains("need_token"), "{reply}");
        assert!(!session.ready());
    }

    #[test]
    fn twist_is_clamped_to_the_phone_envelope() {
        assert_eq!(clamp_twist(0.9, -3.0), (VX_MAX, -VYAW_MAX));
        assert_eq!(clamp_twist(-5.0, 2.0), (VX_MIN, VYAW_MAX));
        assert_eq!(clamp_twist(0.1, 0.1), (0.1, 0.1));
    }

    #[test]
    fn head_is_clamped_to_the_phone_envelope() {
        assert_eq!(
            clamp_head([0.0, 3.0, -2.0, 0.0]),
            [0.0, HEAD_MAX, -HEAD_MAX, 0.0]
        );
    }

    #[test]
    fn a_string_velocity_is_zero_not_a_panic() {
        assert_eq!(as_float(Some(&json!("0.2"))), 0.0, "布尔与字符串不是数字");
    }
}
