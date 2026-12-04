use crate::audio;
use anyhow::Error;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tracing::{info, warn};

/// 常见的语音不可用原因。每一种对应 `prompts/error-*.wav` 的一段本地提示。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ErrorKind {
    Network,
    Auth,
    Audio,
    Time,
    Cloud,
}

impl ErrorKind {
    fn file(self) -> &'static str {
        match self {
            Self::Network => "error-network.wav",
            Self::Auth => "error-auth.wav",
            Self::Audio => "error-audio.wav",
            Self::Time => "error-time.wav",
            Self::Cloud => "error-cloud.wav",
        }
    }
}

/// 本地错误提示播放器：同类错误 60 秒内只提示一次，避免断网时每秒刷屏。
pub struct ErrorPrompts {
    dir: String,
    last: Mutex<HashMap<ErrorKind, Instant>>,
}

impl ErrorPrompts {
    pub fn new() -> Self {
        let dir = std::env::var("DUCKVOICE_PROMPT_DIR")
            .unwrap_or_else(|_| "/home/duck/duckvoice/prompts".to_string());
        Self {
            dir,
            last: Mutex::new(HashMap::new()),
        }
    }

    /// 播放对应错误的本地语音；没有素材时退回短提示音。返回是否真的播了 wav。
    pub fn play(&self, kind: ErrorKind) -> bool {
        {
            let mut last = self.last.lock().unwrap_or_else(|error| error.into_inner());
            let now = Instant::now();
            if let Some(at) = last.get(&kind) {
                if now.duration_since(*at) < Duration::from_secs(60) {
                    return false;
                }
            }
            last.insert(kind, now);
        }

        let path = format!("{}/{}", self.dir, kind.file());
        if Path::new(&path).is_file() {
            match audio::play_file(&path) {
                Ok(()) => {
                    info!(?kind, "error prompt played");
                    return true;
                }
                Err(error) => warn!(%error, ?kind, "error prompt failed"),
            }
        } else {
            warn!(?kind, path = %path, "error prompt missing");
        }
        let _ = audio::play_tone(330.0, 240);
        false
    }
}

impl Default for ErrorPrompts {
    fn default() -> Self {
        Self::new()
    }
}

/// 从 anyhow 错误链里判断最可能的原因；判断不了就归到云端服务。
pub fn classify(error: &Error) -> ErrorKind {
    classify_text(&format!("{error:#}"))
}

pub fn classify_text(text: &str) -> ErrorKind {
    let text = text.to_lowercase();
    let has = |needles: &[&str]| needles.iter().any(|needle| text.contains(needle));

    if has(&[
        "401",
        "403",
        "unauthor",
        "api key",
        "apikey",
        "authentication",
        "permission",
        "access denied",
        "invalid token",
        "invalid credential",
    ]) {
        return ErrorKind::Auth;
    }
    if has(&[
        "certificate",
        "tls",
        "handshake",
        "not yet valid",
        "expired",
        "clock",
        "time skew",
        "system time",
    ]) {
        return ErrorKind::Time;
    }
    if has(&[
        "dns",
        "name or service",
        "failed to lookup",
        "resolve",
        "network is unreachable",
        "no route",
        "connection refused",
        "timed out",
        "timeout",
        "failed to connect",
        "connect error",
        "unreachable",
    ]) {
        return ErrorKind::Network;
    }
    if has(&[
        "microphone",
        "arecord",
        "aplay",
        "paplay",
        "audio device",
        "pulse",
    ]) {
        return ErrorKind::Audio;
    }
    ErrorKind::Cloud
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{anyhow, Context};

    #[test]
    fn classifies_common_failures() {
        assert_eq!(
            classify(&anyhow!("dns error: name or service not known")),
            ErrorKind::Network
        );
        assert_eq!(
            classify(&anyhow!("HTTP 401 unauthorized: invalid api key")),
            ErrorKind::Auth
        );
        assert_eq!(
            classify(&anyhow!("tls handshake failed: certificate has expired")),
            ErrorKind::Time
        );
        assert_eq!(
            classify(&anyhow!("arecord: audio device unavailable")),
            ErrorKind::Audio
        );
        assert_eq!(
            classify(&anyhow!("server overloaded, try later")),
            ErrorKind::Cloud
        );
    }

    #[test]
    fn classifies_wrapped_anyhow_chain() {
        let error = anyhow!("failed to connect to realtime endpoint")
            .context("realtime websocket connect failed");
        assert_eq!(classify(&error), ErrorKind::Network);
    }
}
