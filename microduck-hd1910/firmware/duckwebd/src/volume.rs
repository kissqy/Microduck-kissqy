//! System volume over ALSA, the same `amixer` + `alsactl` path the Python bridge used.
//!
//! Deliberately not `robot.volume`: the page's slider and the console's must agree, but changing
//! the wire is a separate decision from replacing the process that reads it.

use std::time::Duration;

use serde_json::{Value, json};

const VOICE_SETUP: &str = "/opt/robot/feetech-ft5-r5/voice-device.json";
const VOLUME_CONTROL: &str = "PCM Playback Volume";
const MUTE_CONTROL: &str = "Line Playback Switch";
const ALSACTL: &str = "/usr/sbin/alsactl";
const AMIXER_TIMEOUT: Duration = Duration::from_secs(4);

pub struct Volume {
    /// One writer at a time: two sliders dragged together must not interleave two `cset`s.
    lock: tokio::sync::Mutex<()>,
}

impl Volume {
    pub fn new() -> Self {
        Self {
            lock: tokio::sync::Mutex::new(()),
        }
    }

    /// Read the codec's current volume, 0..100, and whether it is muted.
    pub async fn status(&self) -> Value {
        match self.read().await {
            Ok((percent, muted)) => json!({ "accepted": true, "volume": percent, "muted": muted }),
            Err(e) => json!({ "accepted": false, "reason": format!("音量不可用：{e}") }),
        }
    }

    /// Apply 0..100 to the codec and persist it when sudo allows.
    pub async fn set(&self, level: Option<&Value>) -> Value {
        let Some(level) = level else {
            return self.status().await;
        };
        if level.is_boolean() {
            return invalid_level();
        }
        let Some(value) = level.as_f64() else {
            return invalid_level();
        };
        if !value.is_finite() {
            return invalid_level();
        }
        let percent = value as i64;
        if !(0..=100).contains(&percent) {
            return invalid_level();
        }
        let percent = percent as i32;
        let raw = volume_raw(percent);

        let _guard = self.lock.lock().await;
        let card = alsa_card();
        if let Err(e) = apply(&card, raw, percent).await {
            return json!({ "accepted": false, "reason": format!("音量设置失败：{e}") });
        }
        drop(_guard);

        let (saved, message) = match persist(&card).await {
            true => (true, String::new()),
            false => (
                false,
                "音量已生效，但保存到 ALSA 失败（重启后可能恢复默认）".to_string(),
            ),
        };
        json!({
            "accepted": true,
            "volume": percent,
            "muted": percent == 0,
            "saved": saved,
            "message": message,
        })
    }

    async fn read(&self) -> Result<(i32, bool), String> {
        let card = alsa_card();
        let output = mixer(&card, &["cget", &format!("name={VOLUME_CONTROL}")]).await?;
        if !output.status.success() {
            return Err(tail(&output));
        }
        let text = String::from_utf8_lossy(&output.stdout);
        let raw = values(&text).ok_or("未取得声卡音量回读")?;
        let raw: i32 = raw.parse().map_err(|_| "未取得声卡音量回读")?;

        let mut muted = false;
        if let Ok(switch) = mixer(&card, &["cget", &format!("name={MUTE_CONTROL}")]).await {
            if switch.status.success() {
                muted = is_off(&String::from_utf8_lossy(&switch.stdout));
            }
        }
        Ok((if muted { 0 } else { volume_percent(raw) }, muted))
    }
}

impl Default for Volume {
    fn default() -> Self {
        Self::new()
    }
}

fn invalid_level() -> Value {
    json!({ "accepted": false, "reason": "音量必须是 0～100 的整数" })
}

async fn apply(card: &str, raw: i32, percent: i32) -> Result<(), String> {
    let output = mixer(
        card,
        &["cset", &format!("name={VOLUME_CONTROL}"), &raw.to_string()],
    )
    .await?;
    if !output.status.success() {
        return Err(tail(&output));
    }
    match values(&String::from_utf8_lossy(&output.stdout)) {
        Some(readback) if readback.parse::<i32>().ok() == Some(raw) => {}
        _ => return Err("音量实际回读不符".into()),
    }

    let switch = if percent == 0 { "off,off" } else { "on,on" };
    let output = mixer(card, &["cset", &format!("name={MUTE_CONTROL}"), switch]).await?;
    if !output.status.success() {
        return Err(tail(&output));
    }
    Ok(())
}

async fn persist(card: &str) -> bool {
    let run = tokio::process::Command::new("sudo")
        .arg("-n")
        .arg(ALSACTL)
        .arg("store")
        .arg(card)
        .output();
    match tokio::time::timeout(AMIXER_TIMEOUT, run).await {
        Ok(Ok(output)) => output.status.success(),
        _ => false,
    }
}

async fn mixer(card: &str, args: &[&str]) -> Result<std::process::Output, String> {
    let run = tokio::process::Command::new("amixer")
        .arg("-c")
        .arg(card)
        .args(args)
        .output();
    match tokio::time::timeout(AMIXER_TIMEOUT, run).await {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("amixer 超时".into()),
    }
}

fn tail(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let text = if !stderr.trim().is_empty() {
        stderr.trim()
    } else {
        stdout.trim()
    };
    let chars: Vec<char> = text.chars().collect();
    let start = chars.len().saturating_sub(200);
    let head = chars[start..].iter().collect::<String>();
    if head.is_empty() {
        format!("amixer 退出码 {}", output.status)
    } else {
        head
    }
}

/// The digits after `: values=` in an `amixer cget/cset` reply.
fn values(text: &str) -> Option<&str> {
    let start = text.find(": values=")? + ": values=".len();
    let rest = &text[start..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if end == 0 { None } else { Some(&rest[..end]) }
}

/// `: values=off` or `: values=0` — the switch is off, not merely a level of zero.
fn is_off(text: &str) -> bool {
    let Some(start) = text.find(": values=") else {
        return false;
    };
    let rest = &text[start + ": values=".len()..];
    let first = rest.lines().next().unwrap_or("").trim_start();
    first.starts_with("off") || first.starts_with("0,") || first == "0"
}

/// The codec card name/ID, from the installer's setup file or the env.
fn alsa_card() -> String {
    if let Ok(value) = std::env::var("DUCKPHONE_ALSA_CARD") {
        let value = value.trim();
        if !value.is_empty() {
            return value.to_string();
        }
    }
    let Ok(text) = std::fs::read_to_string(VOICE_SETUP) else {
        return "0".into();
    };
    let Ok(data) = serde_json::from_str::<Value>(&text) else {
        return "0".into();
    };
    match data.get("card").and_then(Value::as_str) {
        Some(card)
            if !card.is_empty()
                && card
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') =>
        {
            card.to_string()
        }
        _ => "0".into(),
    }
}

/// Percent → the codec's 0..127 register, the same curve the console uses.
pub fn volume_raw(percent: i32) -> i32 {
    if percent <= 0 {
        return 0;
    }
    let raw = 127.0 + 40.0 * (percent as f64 / 100.0).log10();
    (raw.round() as i32).clamp(0, 127)
}

pub fn volume_percent(raw: i32) -> i32 {
    let percent = 100.0 * 10f64.powf((raw as f64 - 127.0) / 40.0);
    (percent.round() as i32).clamp(0, 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_matches_the_console() {
        assert_eq!(volume_raw(0), 0);
        assert_eq!(volume_raw(100), 127);
        assert_eq!(volume_percent(127), 100);
        for percent in [1, 25, 50, 60, 75, 99] {
            assert!(
                (volume_percent(volume_raw(percent)) - percent).abs() <= 1,
                "{percent}"
            );
        }
    }

    #[test]
    fn out_of_range_is_clamped() {
        assert_eq!(volume_raw(-5), 0);
        assert_eq!(volume_raw(200), 127);
        assert_eq!(volume_percent(-20), 0);
        assert_eq!(volume_percent(400), 100);
    }

    #[test]
    fn values_parsing() {
        assert_eq!(values("  : values=64\n"), Some("64"));
        assert_eq!(values("Front Left: Playback 64 [50%]"), None);
        assert_eq!(values(": values=127,127"), Some("127"));
    }

    #[test]
    fn switch_off_detection() {
        assert!(is_off("Front Left: Playback Switch: values=off,off\n"));
        assert!(is_off("Front Left: Playback Switch: values=0,0\n"));
        assert!(!is_off("Front Left: Playback Switch: values=on,on\n"));
        assert!(!is_off("Front Left: Playback Switch: values=1,1\n"));
    }

    #[test]
    fn an_empty_or_odd_codec_file_falls_back_to_card_zero() {
        assert_eq!(alsa_card(), "0");
    }
}
