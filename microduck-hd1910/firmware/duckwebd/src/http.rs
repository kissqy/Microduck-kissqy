//! The HTTP surface: the PWA's files, health, and the few JSON endpoints the debug console reads.

use std::sync::Arc;

use axum::{
    Json, Router,
    body::Bytes,
    extract::State,
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::{Value, json};
use tower::ServiceBuilder;
use tower_http::{cors::CorsLayer, services::ServeDir, set_header::SetResponseHeaderLayer};

use crate::App;

pub fn router(app: Arc<App>) -> Router {
    // The page is a PWA and reloads on every service worker update, so its files must not be
    // cached without revalidation. `nosniff` matches the Python server: the extension map there
    // was explicit and the header was set on every file.
    let statics = ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::overriding(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=0, must-revalidate"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .service(ServeDir::new(app.static_dir.clone()));

    Router::new()
        .route("/healthz", get(healthz))
        .route("/api/status", get(status))
        .route(
            "/api/dynamic-sound",
            get(dynamic_sound).post(dynamic_sound_post),
        )
        .route(
            "/api/audio-config",
            get(audio_config).post(audio_config_post),
        )
        // `sendBeacon` on pagehide/visibilitychange. Always safe to honour without a token:
        // the worst a stranger can do is halt a robot.
        .route("/stop", post(stop_beacon))
        .route("/ws", get(crate::ws::upgrade))
        .fallback_service(statics)
        // The debug console is served from a different port on the same board.
        .layer(CorsLayer::permissive())
        .with_state(app)
}

async fn healthz(State(app): State<Arc<App>>) -> Response {
    // Three answers, not two: "the daemon is not there" and "it is there but will refuse to
    // move" are different phone calls.
    let (status, body) = if !app.bridge.online() {
        (StatusCode::SERVICE_UNAVAILABLE, "robotd-unreachable\n")
    } else if app.bridge.readonly() {
        (StatusCode::OK, "read-only\n")
    } else {
        (StatusCode::OK, "ok\n")
    };
    (
        status,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        body,
    )
        .into_response()
}

async fn status(State(app): State<Arc<App>>) -> Json<Value> {
    Json(json!({
        "online": app.bridge.online(),
        // The Python bridge reports the driver's name, or `""` with nobody at the wheel.
        "sessions": app.sessions.driver_name(),
        "dynamicSound": app.bridge.dynamic_sound(),
    }))
}

/// The page is closing (or going into the background). The beacon does not wait for `robotd`:
/// a stop the phone cannot hear the answer to still has to be delivered, and the response is
/// worthless to a page that is already unloading.
async fn stop_beacon(State(app): State<Arc<App>>) -> StatusCode {
    let driver = app.sessions.driver_name();
    let driver = if driver.is_empty() {
        "无驾驶者"
    } else {
        &driver
    };
    // Logged because otherwise "did the beacon actually arrive?" is unanswerable from the
    // outside, and that question decides whether a vanished page left the robot running.
    tracing::info!("收到 /stop beacon（{driver}）");
    if let Some(driver) = app.sessions.driver() {
        driver.set_driving(false);
    }
    let bridge = Arc::clone(&app.bridge);
    tokio::spawn(async move { bridge.beacon_stop().await });
    StatusCode::NO_CONTENT
}

async fn dynamic_sound(State(app): State<Arc<App>>) -> Json<Value> {
    Json(json!({ "enabled": app.bridge.dynamic_sound() }))
}

/// The console's toggle. `enabled` is explicit; `toggle` flips whatever is current.
async fn dynamic_sound_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let Ok(payload) = serde_json::from_slice::<Value>(&body) else {
        return bad("bad_json");
    };
    let Some(object) = payload.as_object() else {
        return bad("bad_json");
    };
    let enabled = if let Some(value) = object.get("enabled") {
        match value.as_bool() {
            Some(on) => on,
            None => return bad("enabled 必须是布尔值"),
        }
    } else if object
        .get("toggle")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        !app.bridge.dynamic_sound()
    } else {
        return bad("需要 enabled 或 toggle");
    };
    let enabled = app.bridge.set_dynamic_sound(enabled);
    app.director.note_input();
    Json(json!({ "enabled": enabled })).into_response()
}

async fn audio_config(State(app): State<Arc<App>>) -> Json<Value> {
    Json(json!({ "accepted": true, "config": app.audio.snapshot() }))
}

/// Save a patch, a bare config object, or reset to the defaults.
async fn audio_config_post(State(app): State<Arc<App>>, body: Bytes) -> Response {
    let Ok(payload) = serde_json::from_slice::<Value>(&body) else {
        return bad("bad_json");
    };
    let Some(object) = payload.as_object() else {
        return bad("bad_json");
    };

    let config = if object
        .get("reset")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        app.audio.reset()
    } else {
        // `{"patch": {...}}` and a bare `{...}` mean the same thing here.
        let patch = match object.get("patch") {
            Some(patch) if !patch.is_object() => return bad("patch 必须是对象"),
            Some(patch) => patch,
            None => &payload,
        };
        match app.audio.update(patch) {
            Ok(config) => config,
            Err(reason) => return bad(&reason),
        }
    };

    app.sessions
        .broadcast(&json!({ "t": "audioConfig", "config": config }).to_string());
    app.director.note_input();
    Json(json!({ "accepted": true, "config": config })).into_response()
}

fn bad(reason: &str) -> Response {
    (
        StatusCode::BAD_REQUEST,
        Json(json!({ "accepted": false, "reason": reason })),
    )
        .into_response()
}
