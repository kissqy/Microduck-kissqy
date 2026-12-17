use crate::config::{Config, ConfigView};
use crate::state::{self, Persisted};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use tracing::{info, warn};

const MAX_REQUEST_BYTES: usize = 8 << 10;

#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Status,
    Set {
        #[serde(default)]
        enabled: Option<bool>,
    },
    Cancel,
    MarkOnboarded,
}

#[derive(Debug, Serialize)]
struct Reply {
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<Status>,
}

impl Reply {
    fn ok(status: Status) -> Self {
        Self {
            ok: true,
            error: None,
            status: Some(status),
        }
    }

    fn err(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: Some(message.into()),
            status: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub version: String,
    pub pid: u32,
    pub uptime_s: u64,
    pub enabled: bool,
    pub onboarded: bool,
    pub first_run: bool,
    pub phase: &'static str,
    /// 每次取消/关闭递增，后面的音频与请求据此作废。
    pub generation: u64,
    pub configured: ConfigView,
}

struct Inner {
    enabled: bool,
    onboarded: bool,
    generation: u64,
}

pub struct Control {
    config: Config,
    inner: Mutex<Inner>,
    started: Instant,
}

impl Control {
    pub fn new(config: Config) -> Self {
        let saved = state::load(&config.state_path);
        Self {
            inner: Mutex::new(Inner {
                // 开机偏好只决定“开局怎么打招呼”，不决定麦克风开不开：偏好为“只播启动音”时
                // 仍然要能听唤醒词，否则机器人就彻底不听人说话了（2026-12-04 实机踩到）。
                // 上次退出时用户显式关掉语音（`set enabled=false`）则保持关闭。
                enabled: saved.enabled || config.startup_interactive,
                onboarded: saved.onboarded,
                generation: 0,
            }),
            config,
            started: Instant::now(),
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// 开机是否要播放唤醒提示音并直接开始对话；只影响开局，不影响唤醒词监听。
    pub fn startup_interactive(&self) -> bool {
        self.config.startup_interactive
    }

    pub fn status(&self) -> Status {
        let inner = self.lock();
        Status {
            version: env!("CARGO_PKG_VERSION").to_string(),
            pid: std::process::id(),
            uptime_s: self.started.elapsed().as_secs(),
            enabled: inner.enabled,
            onboarded: inner.onboarded,
            first_run: inner.enabled && !inner.onboarded,
            phase: if inner.enabled { "idle" } else { "disabled" },
            generation: inner.generation,
            configured: self.config.view(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|poison| poison.into_inner())
    }

    fn persist(&self, inner: &Inner) {
        let snapshot = Persisted {
            enabled: inner.enabled,
            onboarded: inner.onboarded,
        };
        if let Err(error) = state::save(&self.config.state_path, &snapshot) {
            warn!(%error, "failed to persist state");
        }
    }

    fn process(&self, line: &str) -> Reply {
        let request: Request = match serde_json::from_str(line) {
            Ok(request) => request,
            Err(error) => return Reply::err(format!("invalid request: {error}")),
        };
        match request {
            Request::Status => Reply::ok(self.status()),
            Request::Set { enabled } => {
                {
                    let mut inner = self.lock();
                    if let Some(enabled) = enabled {
                        if inner.enabled != enabled {
                            inner.enabled = enabled;
                            inner.generation += 1;
                            info!(enabled, generation = inner.generation, "voice switch changed");
                            self.persist(&inner);
                        }
                    }
                }
                Reply::ok(self.status())
            }
            Request::Cancel => {
                let generation = {
                    let mut inner = self.lock();
                    inner.generation += 1;
                    inner.generation
                };
                info!(generation, "cancel requested");
                Reply::ok(self.status())
            }
            Request::MarkOnboarded => {
                {
                    let mut inner = self.lock();
                    if !inner.onboarded {
                        inner.onboarded = true;
                        self.persist(&inner);
                        info!("onboarding marked complete");
                    }
                }
                Reply::ok(self.status())
            }
        }
    }
}

pub async fn serve(
    control: Arc<Control>,
    socket: PathBuf,
    mut shutdown: watch::Receiver<bool>,
) -> Result<()> {
    if let Some(parent) = socket.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .with_context(|| format!("create {}", parent.display()))?;
    }
    if socket.exists() {
        tokio::fs::remove_file(&socket)
            .await
            .with_context(|| format!("remove stale {}", socket.display()))?;
    }
    let listener = UnixListener::bind(&socket)
        .with_context(|| format!("bind {}", socket.display()))?;
    info!(path = %socket.display(), "control socket listening");

    loop {
        tokio::select! {
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
            accepted = listener.accept() => {
                match accepted {
                    Ok((stream, _)) => {
                        let control = control.clone();
                        tokio::spawn(async move { handle(stream, control).await });
                    }
                    Err(error) => {
                        warn!(%error, "accept failed");
                        break;
                    }
                }
            }
        }
    }

    let _ = tokio::fs::remove_file(&socket).await;
    info!("control socket closed");
    Ok(())
}

async fn handle(stream: UnixStream, control: Arc<Control>) {
    let (read, write) = stream.into_split();
    let mut reader = BufReader::new(read);
    let mut writer = BufWriter::new(write);
    let mut line = String::new();
    loop {
        line.clear();
        match reader.read_line(&mut line).await {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                warn!(%error, "control read failed");
                break;
            }
        }
        if line.len() > MAX_REQUEST_BYTES {
            let _ = write_json(&mut writer, &Reply::err("request too large")).await;
            break;
        }
        let reply = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            control.process(line.trim_end())
        })) {
            Ok(reply) => reply,
            Err(_) => Reply::err("internal error"),
        };
        if write_json(&mut writer, &reply).await.is_err() {
            break;
        }
    }
}

async fn write_json(writer: &mut BufWriter<tokio::net::unix::OwnedWriteHalf>, reply: &Reply) -> Result<()> {
    let mut text = serde_json::to_vec(reply)?;
    text.push(b'\n');
    writer.write_all(&text).await?;
    writer.flush().await?;
    Ok(())
}

pub async fn client(socket: &Path, request: &Request) -> Result<String> {
    let stream = UnixStream::connect(socket)
        .await
        .with_context(|| format!("connect {}", socket.display()))?;
    let mut writer = BufWriter::new(stream);
    let mut text = serde_json::to_vec(request)?;
    text.push(b'\n');
    writer.write_all(&text).await?;
    writer.flush().await?;
    let mut reader = BufReader::new(writer.into_inner());
    let mut line = String::new();
    reader.read_line(&mut line).await?;
    Ok(line.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{AsrConfig, LlmConfig, RealtimeConfig, TtsConfig};

    fn control() -> Control {
        control_with(false)
    }

    fn control_with(startup_interactive: bool) -> Control {
        build(startup_interactive, None)
    }

    /// 预置上次退出时的语音开关，用来区分“从没开过”和“开过、只是开机偏好为启动音”。
    fn control_seeded(startup_interactive: bool, saved_enabled: bool) -> Control {
        build(startup_interactive, Some(saved_enabled))
    }

    fn build(startup_interactive: bool, saved_enabled: Option<bool>) -> Control {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let unique = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "duckvoice-control-{}-{unique}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        if let Some(enabled) = saved_enabled {
            std::fs::write(
                dir.join("state.json"),
                format!(r#"{{"enabled":{enabled},"onboarded":true}}"#),
            )
            .unwrap();
        }
        Control::new(Config {
            env_path: dir.join("env"),
            socket_path: dir.join("control.sock"),
            state_path: dir.join("state.json"),
            startup_interactive,
            tts: TtsConfig {
                api_key: String::new(),
                resource_id: "seed-tts-2.0".into(),
                speaker: String::new(),
                endpoint: String::new(),
            },
            asr: AsrConfig {
                api_key: String::new(),
                resource_id: "volc.seedasr.auc".into(),
                endpoint: String::new(),
            },
            llm: LlmConfig {
                api_key: String::new(),
                model: "m".into(),
                base_url: String::new(),
            },
            realtime: RealtimeConfig {
                api_key: String::new(),
                speaker: String::new(),
                endpoint: String::new(),
                resource_id: String::new(),
            },
            motion: crate::config::MotionConfig {
                enabled: false,
                socket_path: dir.join("robotd.sock"),
                vx: 0.12,
                vy: 0.08,
                vyaw: 0.5,
                pulse_ms: 1000,
                max_ms: 1500,
                continuous_max_ms: 8000,
                deny_wav: String::new(),
                update_marker: dir.join("installing"),
                native_journal: dir.join("journal.json"),
                pad_mapping: dir.join("mapping-state.json"),
            },
        })
    }

    #[test]
    fn parses_requests() {
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"cmd":"status"}"#).unwrap(),
            Request::Status
        );
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"cmd":"set","enabled":true}"#).unwrap(),
            Request::Set {
                enabled: Some(true)
            }
        );
        assert_eq!(
            serde_json::from_str::<Request>(r#"{"cmd":"mark_onboarded"}"#).unwrap(),
            Request::MarkOnboarded
        );
        assert!(serde_json::from_str::<Request>(r#"{"cmd":"set","enabled":"yes"}"#).is_err());
    }

    #[test]
    fn switch_and_onboarding() {
        let control = control();
        assert!(!control.status().enabled);
        let reply = control.process(r#"{"cmd":"set","enabled":true}"#);
        assert!(reply.ok);
        let status = reply.status.unwrap();
        assert!(status.enabled && status.first_run);
        let reply = control.process(r#"{"cmd":"mark_onboarded"}"#);
        assert!(!reply.status.unwrap().first_run);
        let before = control.status().generation;
        control.process(r#"{"cmd":"cancel"}"#);
        assert_eq!(control.status().generation, before + 1);
        let reply = control.process(r#"{"cmd":"set","enabled":false}"#);
        let status = reply.status.unwrap();
        assert!(!status.enabled && status.phase == "disabled");
    }

    #[test]
    fn rejects_bad_json() {
        let reply = control().process("not json");
        assert!(!reply.ok);
        assert!(reply.error.unwrap().starts_with("invalid request"));
    }

    #[test]
    fn the_startup_preference_opens_the_microphone() {
        let control = control_with(true);
        let status = control.status();
        assert!(status.enabled);
        assert!(control.startup_interactive());
        assert_eq!(status.phase, "idle");
    }

    /// 偏好为“只播启动音”时麦克风仍然要开：唤醒词不能因为开机偏好而失效。
    #[test]
    fn the_greeting_preference_keeps_the_wake_word_listening() {
        let control = control_seeded(false, true);
        assert!(!control.startup_interactive());
        assert!(control.status().enabled);
    }
}
