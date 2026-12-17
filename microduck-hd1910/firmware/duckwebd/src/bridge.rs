//! The robotd link: one 20 Hz subscription, one 1 Hz health poll, the padd check, and the
//! intent writer.
//!
//! Continuous intents (`robot.move`, `robot.head`) go through a write-only connection with a
//! bounded queue: a stick frame is worthless once a newer one exists, so a backlog is dropped
//! rather than delivered late. Discrete calls are one-shot connections through
//! [`duck_bridge::ask`] — the question and its answer share a socket, which is exactly what a
//! request means, and a stuck call cannot silence the state stream.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use duck_bridge::{Lane, Pool, Sockets, Upstream, ask};
use duck_ipc_proto as proto;
use serde_json::Value;
use tokio::sync::{broadcast, mpsc};

/// How many continuous intents may wait for the socket. At 50 Hz this is under a second of
/// stick frames: enough to ride out a scheduling hiccup, small enough that recovering never
/// replays stale motion.
const INTENT_QUEUE: usize = 64;

/// Deadlines copied from the Python bridge, where each was chosen against `robotd`'s own work:
/// `stop` stores a value, `init` ramps motors, `rebootMotors` talks to fifteen servos.
const TIMEOUT_STOP: Duration = Duration::from_secs(2);
const TIMEOUT_INIT: Duration = Duration::from_secs(6);
const TIMEOUT_ENABLE: Duration = Duration::from_secs(4);
const TIMEOUT_RELAX: Duration = Duration::from_secs(4);
const TIMEOUT_REBOOT: Duration = Duration::from_secs(8);
const TIMEOUT_SHUTDOWN: Duration = Duration::from_secs(4);
const TIMEOUT_PROMPT: Duration = Duration::from_secs(3);
const TIMEOUT_SKILL: Duration = Duration::from_secs(4);

/// How long the subscription may be silent before it is considered dead and re-made. `robotd`
/// publishes at `hz`, so three seconds is dozens of missed frames rather than a slow tick.
const SUBSCRIBE_SILENCE: Duration = Duration::from_secs(3);

/// One second, matching the Python bridge: battery and temperatures do not need to be faster.
const HEALTH_PERIOD: Duration = Duration::from_secs(1);

/// Scanning `/proc/*/comm` beats shelling out to systemctl, and it answers the question the page
/// actually has — "is something else writing `robot.move`" — which is broader than "is the unit
/// active".
const PADD_PERIOD: Duration = Duration::from_secs(2);

pub struct Bridge {
    pub(crate) state: RwLock<Option<Value>>,
    pub(crate) health: RwLock<Value>,
    pub(crate) online: AtomicBool,
    pub(crate) readonly: AtomicBool,
    pub(crate) ro_reason: RwLock<String>,
    pub(crate) padd: AtomicBool,
    pub(crate) dynamic_sound: AtomicBool,
    pub(crate) version: RwLock<String>,
    /// Whether the page may stop the gamepad service at all (`--no-padd-control` turns it off).
    pub(crate) padd_control: bool,
    robot_socket: PathBuf,
    intents: mpsc::Sender<proto::Call>,
    intent_rx: tokio::sync::Mutex<Option<mpsc::Receiver<proto::Call>>>,
    tx: broadcast::Sender<String>,
}

impl Bridge {
    pub fn new(padd_control: bool, robot_socket: PathBuf) -> Self {
        let (tx, _) = broadcast::channel(64);
        let (intents, intent_rx) = mpsc::channel(INTENT_QUEUE);
        Self {
            state: RwLock::new(None),
            health: RwLock::new(Value::Object(Default::default())),
            online: AtomicBool::new(false),
            readonly: AtomicBool::new(false),
            ro_reason: RwLock::new(String::new()),
            padd: AtomicBool::new(false),
            dynamic_sound: AtomicBool::new(false),
            version: RwLock::new(String::new()),
            padd_control,
            robot_socket,
            intents,
            intent_rx: tokio::sync::Mutex::new(Some(intent_rx)),
            tx,
        }
    }

    pub fn online(&self) -> bool {
        self.online.load(Ordering::Relaxed)
    }

    pub fn readonly(&self) -> bool {
        self.readonly.load(Ordering::Relaxed)
    }

    pub fn padd(&self) -> bool {
        self.padd.load(Ordering::Relaxed)
    }

    pub fn dynamic_sound(&self) -> bool {
        self.dynamic_sound.load(Ordering::Relaxed)
    }

    pub fn padd_can_stop(&self) -> bool {
        self.padd_control
    }

    pub fn subscribe(&self) -> broadcast::Receiver<String> {
        self.tx.subscribe()
    }

    /// Start the background loops. Called once, before the HTTP server is bound.
    pub fn start(self: &Arc<Self>, hz: u32) {
        let this = Arc::clone(self);
        let socket = self.robot_socket.clone();
        tokio::spawn(async move { this.subscribe_loop(socket, hz).await });

        let this = Arc::clone(self);
        let socket = self.robot_socket.clone();
        tokio::spawn(async move { this.health_loop(socket).await });

        let this = Arc::clone(self);
        tokio::spawn(async move { this.intent_loop().await });

        let this = Arc::clone(self);
        tokio::spawn(async move { this.padd_loop().await });
    }

    fn sockets(&self) -> Sockets {
        Sockets {
            updater: PathBuf::from("/run/updaterd.sock"),
            robot: self.robot_socket.clone(),
            config: PathBuf::from("/run/configd.sock"),
        }
    }

    /// Write-only pump for continuous intents. The pool forwards whatever its socket says into
    /// a channel nothing reads: a notification has no reply, and the one error a daemon could
    /// send back is not something a 50 Hz stick path can act on.
    async fn intent_loop(&self) {
        let Some(mut rx) = self.intent_rx.lock().await.take() else {
            return;
        };
        let (tx, mut replies) = mpsc::channel::<String>(256);
        tokio::spawn(async move { while replies.recv().await.is_some() {} });
        let mut pool = Pool::new(self.sockets(), tx);

        while let Some(call) = rx.recv().await {
            let Ok(line) = serde_json::to_string(&proto::Request::notify(&call)) else {
                continue;
            };
            if let Err(e) = pool.send(Upstream::Robot, Lane::Stream, &line).await {
                tracing::debug!(error = %e, "连续意图发送失败");
            }
        }
    }

    /// Queue a continuous intent. Dropped when the queue is full — the next frame supersedes it.
    fn notify(&self, call: proto::Call) {
        if self.intents.try_send(call).is_err() {
            tracing::debug!("意图队列已满，丢弃一帧");
        }
    }

    /// One discrete call on its own connection. `robotd`'s refusal is an `Err`, which the
    /// caller turns into `ack.ok=false` with the daemon's own reason.
    pub async fn call(&self, call: &proto::Call, timeout: Duration) -> Result<Value, String> {
        let response = ask("robotd", &self.robot_socket, call, timeout).await?;
        response.result_as::<Value>().map_err(|e| e.to_string())
    }

    pub async fn stop(&self) -> Result<Value, String> {
        self.call(&proto::Call::RobotStop, TIMEOUT_STOP).await
    }

    pub async fn init(&self) -> Result<Value, String> {
        self.call(&proto::Call::RobotInit, TIMEOUT_INIT).await
    }

    pub async fn enable(&self, on: bool) -> Result<Value, String> {
        self.call(
            &proto::Call::RobotEnable(proto::EnableParams { on, toggle: false }),
            TIMEOUT_ENABLE,
        )
        .await
    }

    pub async fn relax(&self) -> Result<Value, String> {
        self.call(&proto::Call::RobotRelax, TIMEOUT_RELAX).await
    }

    pub async fn reboot_motors(&self) -> Result<Value, String> {
        self.call(
            &proto::Call::RobotRebootMotors(proto::RebootMotorsParams { ids: Vec::new() }),
            TIMEOUT_REBOOT,
        )
        .await
    }

    pub async fn shutdown(&self) -> Result<Value, String> {
        self.call(&proto::Call::RobotShutdown, TIMEOUT_SHUTDOWN)
            .await
    }

    pub async fn sound(&self, tag: proto::SoundTag, hold: Option<bool>) -> Result<Value, String> {
        self.call(
            &proto::Call::RobotSound(proto::SoundParams { tag, hold }),
            TIMEOUT_PROMPT,
        )
        .await
    }

    pub async fn action(
        &self,
        action: Option<String>,
        idle: bool,
        sound: bool,
    ) -> Result<Value, String> {
        self.call(
            &proto::Call::RobotAction(proto::ActionParams {
                action,
                idle,
                sound,
            }),
            TIMEOUT_PROMPT,
        )
        .await
    }

    pub async fn policies(&self) -> Result<Value, String> {
        self.call(&proto::Call::RobotPolicies, TIMEOUT_PROMPT).await
    }

    pub async fn do_skill(&self, skill: String) -> Result<Value, String> {
        self.call(
            &proto::Call::RobotDo(proto::DoParams { skill }),
            TIMEOUT_SKILL,
        )
        .await
    }

    pub fn drive(&self, vx: f64, vyaw: f64) {
        self.notify(proto::Call::RobotMove(proto::MoveParams {
            vx,
            vy: 0.0,
            vyaw,
        }));
    }

    pub fn head(&self, neck_pitch: f64, head_pitch: f64, head_yaw: f64, head_roll: f64) {
        self.notify(proto::Call::RobotHead(proto::HeadParams {
            neck_pitch,
            head_pitch,
            head_yaw,
            head_roll,
        }));
    }

    pub fn head_neutral(&self) {
        self.head(0.0, 0.0, 0.0, 0.0);
    }

    /// Release a held `wheee` ride. A notification: nothing waits on the answer, and the
    /// gesture-cancel path in `robotd` is documented to take exactly this shape.
    pub fn release_wheee(&self) {
        self.notify(proto::Call::RobotSound(proto::SoundParams {
            tag: proto::SoundTag::Wheee,
            hold: Some(false),
        }));
    }

    pub fn cancel_action(&self) {
        self.notify(proto::Call::RobotAction(proto::ActionParams {
            sound: false,
            ..Default::default()
        }));
    }

    /// Bring the robot to rest after its driver went away: zero velocity, head neutral, and
    /// end a held ride. The same three steps the Python bridge calls `_safe_stop`.
    pub async fn safe_stop(&self) {
        if let Err(e) = self.stop().await {
            tracing::warn!(error = %e, "归零失败");
            return;
        }
        self.head_neutral();
        self.release_wheee();
    }

    /// The page's `sendBeacon` path: cancel a gesture, then the same rest.
    pub async fn beacon_stop(&self) {
        self.cancel_action();
        if let Err(e) = self.stop().await {
            tracing::warn!(error = %e, "急停归零失败");
        }
        self.head_neutral();
        self.release_wheee();
    }

    /// One global switch for the phone page and the debug console. The page paints from
    /// `state`, so a toggle emits immediately instead of waiting for the next 20 Hz frame.
    pub fn set_dynamic_sound(&self, on: bool) -> bool {
        self.dynamic_sound.store(on, Ordering::Relaxed);
        self.emit();
        on
    }

    /// Stop the gamepad service, if this deployment allows it. Returns the failure reason the
    /// page should show, or an empty string.
    pub async fn stop_padd(&self) -> (bool, String) {
        if !self.padd_control {
            return (false, "未启用 padd 控制".into());
        }
        let run = tokio::process::Command::new("sudo")
            .arg("-n")
            .arg("systemctl")
            .arg("stop")
            .arg("padd")
            .output();
        match tokio::time::timeout(Duration::from_secs(8), run).await {
            Ok(Ok(output)) if output.status.success() => {
                // Give systemd a moment to reap it, then report what the page will see.
                tokio::time::sleep(Duration::from_millis(200)).await;
                self.padd.store(padd_running(), Ordering::Relaxed);
                self.emit();
                (true, String::new())
            }
            Ok(Ok(output)) => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let stdout = String::from_utf8_lossy(&output.stdout);
                let text = if stderr.trim().is_empty() {
                    stdout.trim()
                } else {
                    stderr.trim()
                };
                let detail = text.lines().last().unwrap_or("").trim();
                if detail.is_empty() {
                    (false, format!("systemctl 退出码 {}", output.status))
                } else {
                    (false, detail.to_string())
                }
            }
            Ok(Err(e)) => (false, format!("无法执行 systemctl：{e}")),
            Err(_) => (false, "systemctl 超时".into()),
        }
    }

    async fn subscribe_loop(&self, robot_socket: PathBuf, hz: u32) {
        let sockets = Sockets {
            updater: PathBuf::from("/run/updaterd.sock"),
            robot: robot_socket,
            config: PathBuf::from("/run/configd.sock"),
        };
        let (tx, mut rx) = mpsc::channel::<String>(256);
        let mut pool = Pool::new(sockets, tx);
        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": proto::method::ROBOT_SUBSCRIBE,
            "params": { "hz": hz },
        })
        .to_string();

        loop {
            if let Err(e) = pool.send(Upstream::Robot, Lane::Stream, &request).await {
                tracing::warn!(error = %e, "robotd 订阅失败");
                self.set_offline();
                tokio::time::sleep(Duration::from_secs(3)).await;
                continue;
            }

            loop {
                match tokio::time::timeout(SUBSCRIBE_SILENCE, rx.recv()).await {
                    Ok(Some(line)) => self.on_line(&line),
                    // The reader ended, or the stream went quiet for longer than any healthy
                    // robotd would leave it.
                    Ok(None) => break,
                    Err(_) => break,
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }

    fn on_line(&self, line: &str) {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            return;
        };

        if value.get("method").and_then(Value::as_str) == Some(proto::method::ROBOT_STATE) {
            if let Some(params) = value.get("params") {
                *self.state.write().unwrap() = Some(params.clone());
            }
            self.online.store(true, Ordering::Relaxed);
            self.emit();
            return;
        }

        if let Some(error) = value.get("error") {
            // Commissioning mode: the socket is fine, `robot.subscribe` is what is refused. The
            // page must show live health and say why it cannot drive, not go offline.
            let reason = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("robotd 拒绝了 robot.subscribe")
                .to_string();
            *self.ro_reason.write().unwrap() = reason;
            self.readonly.store(true, Ordering::Relaxed);
            self.online.store(true, Ordering::Relaxed);
            tracing::warn!("robot.subscribe 被拒绝，进入只读模式");
            self.emit();
        }
    }

    async fn health_loop(&self, robot_socket: PathBuf) {
        loop {
            tokio::time::sleep(HEALTH_PERIOD).await;
            match ask(
                "robotd",
                &robot_socket,
                &proto::Call::RobotHealth,
                Duration::from_secs(2),
            )
            .await
            {
                Ok(response) => {
                    if let Ok(value) = response.result_as::<Value>() {
                        if let Some(version) = value.get("version").and_then(Value::as_str) {
                            *self.version.write().unwrap() = version.to_string();
                        }
                        *self.health.write().unwrap() = value;
                        self.online.store(true, Ordering::Relaxed);
                        self.emit();
                    }
                }
                // The subscription is the authority on whether robotd is there; a failed poll
                // says nothing new and must not flicker the page offline.
                Err(e) => tracing::debug!(error = %e, "robot.health 失败"),
            }
        }
    }

    async fn padd_loop(&self) {
        loop {
            let running = padd_running();
            if running != self.padd.load(Ordering::Relaxed) {
                self.padd.store(running, Ordering::Relaxed);
                tracing::info!(running, "手柄服务 padd 状态变化");
                self.emit();
            }
            tokio::time::sleep(PADD_PERIOD).await;
        }
    }

    fn set_offline(&self) {
        self.online.store(false, Ordering::Relaxed);
        *self.state.write().unwrap() = None;
        self.emit();
    }

    pub(crate) fn emit(&self) {
        let _ = self.tx.send(self.snapshot());
    }
}

impl Default for Bridge {
    fn default() -> Self {
        Self::new(true, PathBuf::from("/run/robotd.sock"))
    }
}

/// The seven voice-bank tags the page and the director may ask for.
pub fn sound_tag(tag: &str) -> Option<proto::SoundTag> {
    use proto::SoundTag as Tag;
    match tag {
        "alarm" => Some(Tag::Alarm),
        "greet" => Some(Tag::Greet),
        "inquire" => Some(Tag::Inquire),
        "peck" => Some(Tag::Peck),
        "chirp" => Some(Tag::Chirp),
        "coo" => Some(Tag::Coo),
        "wheee" => Some(Tag::Wheee),
        _ => None,
    }
}

fn padd_running() -> bool {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };
    for entry in entries.flatten() {
        if !entry
            .file_name()
            .to_string_lossy()
            .chars()
            .all(|c| c.is_ascii_digit())
        {
            continue;
        }
        if let Ok(comm) = std::fs::read_to_string(entry.path().join("comm")) {
            if comm.trim() == "padd" {
                return true;
            }
        }
    }
    false
}
