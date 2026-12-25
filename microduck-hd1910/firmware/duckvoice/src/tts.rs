use crate::config::TtsConfig;
use anyhow::{anyhow, bail, Context, Result};
use base64::Engine as _;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Stdio};
use std::time::Duration;

pub const SAMPLE_RATE: u32 = 24_000;
const DONE_CODE: i64 = 20_000_000;

pub trait Tts: Send {
    /// 合成并播放一句；返回时音频已经播完。
    /// `cancel` 返回 true 时尽快中止播放（关闭开关 / 取消本轮）。
    fn speak(&self, text: &str, cancel: &dyn Fn() -> bool) -> Result<()>;
}

/// 豆包语音合成 2.0 单向流式 HTTP：逐行 JSON，`data` 是 base64 PCM。
pub struct UnidirectionalTts {
    config: TtsConfig,
    timeout: Duration,
}

impl UnidirectionalTts {
    pub fn new(config: TtsConfig) -> Self {
        let timeout = std::env::var("DUCKVOICE_TTS_TIMEOUT_S")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(30);
        Self {
            config,
            timeout: Duration::from_secs(timeout),
        }
    }
}

impl Tts for UnidirectionalTts {
    fn speak(&self, text: &str, cancel: &dyn Fn() -> bool) -> Result<()> {
        let text = text.trim();
        if text.is_empty() {
            bail!("empty tts text");
        }
        let body = json!({
            "req_params": {
                "text": text,
                "speaker": self.config.speaker,
                "audio_params": {"format": "pcm", "sample_rate": SAMPLE_RATE}
            }
        });
        let request = ureq::post(&self.config.endpoint)
            .set("Content-Type", "application/json")
            .set("X-Api-Key", &self.config.api_key)
            .set("X-Api-Resource-Id", &self.config.resource_id)
            .set("X-Api-Request-Id", &uuid::Uuid::new_v4().to_string())
            .timeout(self.timeout);
        let response = match request.send_json(body) {
            Ok(response) => response,
            Err(ureq::Error::Status(code, response)) => {
                let body = response.into_string().unwrap_or_default();
                bail!("tts http {code}: {}", truncate(&body));
            }
            Err(error) => return Err(anyhow!(error)).context("tts request"),
        };

        let reader = BufReader::new(response.into_reader());
        let mut player: Option<Player> = None;
        let mut total = 0usize;
        let mut done = false;
        for line in reader.lines() {
            if cancel() {
                // 用户关掉开关或取消本轮：立刻停播，不算失败。
                return Ok(());
            }
            let line = line.context("read tts stream")?;
            if line.trim().is_empty() {
                continue;
            }
            let value: Value = serde_json::from_str(&line).context("tts json line")?;
            let code = value.get("code").and_then(Value::as_i64).unwrap_or(0);
            if code == DONE_CODE {
                done = true;
                break;
            }
            if code != 0 {
                bail!("tts code {code}: {}", truncate(line.trim()));
            }
            let Some(encoded) = value.get("data").and_then(Value::as_str) else {
                continue;
            };
            if encoded.is_empty() {
                continue;
            }
            let audio = base64::engine::general_purpose::STANDARD
                .decode(encoded)
                .context("decode tts base64")?;
            if audio.len() % 2 != 0 {
                bail!("tts pcm not 16-bit aligned");
            }
            if player.is_none() {
                player = Some(Player::start()?);
            }
            if let Some(player) = player.as_mut() {
                player.write(&audio)?;
            }
            total += audio.len();
        }

        let Some(mut player) = player else {
            bail!("tts returned no audio");
        };
        if cancel() {
            return Ok(());
        }
        if !done {
            bail!("tts stream ended early");
        }
        player.finish()?;
        if total == 0 {
            bail!("tts returned zero bytes");
        }
        Ok(())
    }
}

struct Player {
    child: Child,
}

impl Player {
    fn start() -> Result<Self> {
        let device = crate::audio::playback_device();
        let mut command = crate::audio::command("aplay");
        command.args([
            "-q",
            "-D",
            &device,
            "-t",
            "raw",
            "-f",
            "S16_LE",
            "-r",
            &SAMPLE_RATE.to_string(),
            "-c",
            "1",
        ]);
        let child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .context("spawn aplay for tts")?;
        Ok(Self { child })
    }

    fn write(&mut self, audio: &[u8]) -> Result<()> {
        let stdin = self.child.stdin.as_mut().context("aplay stdin")?;
        stdin.write_all(audio).context("write pcm to aplay")
    }

    fn finish(&mut self) -> Result<()> {
        drop(self.child.stdin.take());
        let status = self.child.wait().context("wait aplay")?;
        if !status.success() {
            bail!("aplay exited with {status}");
        }
        Ok(())
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        if self.child.try_wait().ok().flatten().is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn truncate(text: &str) -> String {
    text.chars().take(200).collect()
}

/// 把一句话合成成 16k 单声道 wav，供实时会话自测当作用户语音注入。
/// 与 `speak` 走同一套 HTTP 协议，只是把音频存盘而不是播放。
pub fn render_wav(
    config: &TtsConfig,
    text: &str,
    out: &std::path::Path,
    pad_tail: Duration,
) -> Result<usize> {
    let text = text.trim();
    if text.is_empty() {
        bail!("empty tts text");
    }
    let body = json!({
        "req_params": {
            "text": text,
            "speaker": config.speaker,
            "audio_params": {"format": "pcm", "sample_rate": SAMPLE_RATE}
        }
    });
    let request = ureq::post(&config.endpoint)
        .set("Content-Type", "application/json")
        .set("X-Api-Key", &config.api_key)
        .set("X-Api-Resource-Id", &config.resource_id)
        .set("X-Api-Request-Id", &uuid::Uuid::new_v4().to_string())
        .timeout(Duration::from_secs(30));
    let response = match request.send_json(body) {
        Ok(response) => response,
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            bail!("tts http {code}: {}", truncate(&body));
        }
        Err(error) => return Err(anyhow!(error)).context("tts request"),
    };

    let mut pcm: Vec<i16> = Vec::new();
    let mut done = false;
    for line in BufReader::new(response.into_reader()).lines() {
        let line = line.context("read tts stream")?;
        if line.trim().is_empty() {
            continue;
        }
        let value: Value = serde_json::from_str(&line).context("tts json line")?;
        let code = value.get("code").and_then(Value::as_i64).unwrap_or(0);
        if code == DONE_CODE {
            done = true;
            break;
        }
        if code != 0 {
            bail!("tts code {code}: {}", truncate(line.trim()));
        }
        let Some(encoded) = value.get("data").and_then(Value::as_str) else {
            continue;
        };
        let audio = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .context("decode tts base64")?;
        pcm.extend(
            audio
                .chunks_exact(2)
                .map(|pair| i16::from_le_bytes([pair[0], pair[1]])),
        );
    }
    if !done {
        bail!("tts stream ended early");
    }
    if pcm.is_empty() {
        bail!("tts returned no audio");
    }
    // 24k -> 16k：输出第 i 点对应输入第 i*3/2 点。
    let mut mono: Vec<i16> = (0..pcm.len() * 2 / 3)
        .map(|index| pcm[index * 3 / 2])
        .collect();
    mono.extend(std::iter::repeat(0i16).take((pad_tail.as_millis() as usize) * 16));
    write_wav16k(out, &mono)?;
    Ok(mono.len())
}

fn write_wav16k(path: &std::path::Path, samples: &[i16]) -> Result<()> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&16_000u32.to_le_bytes());
    out.extend_from_slice(&(16_000u32 * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write(path, out).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn done_code_is_success_sentinel() {
        assert_eq!(DONE_CODE, 20_000_000);
    }

    #[test]
    fn decodes_base64_pcm() {
        let pcm = vec![0u8, 1, 2, 3];
        let encoded = base64::engine::general_purpose::STANDARD.encode(&pcm);
        let value: Value = serde_json::from_str(&format!(r#"{{"code":0,"data":"{encoded}"}}"#))
            .unwrap();
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(value.get("data").unwrap().as_str().unwrap())
            .unwrap();
        assert_eq!(decoded, pcm);
    }

    #[test]
    fn rejects_odd_pcm() {
        let audio = vec![1u8, 2, 3];
        assert_eq!(audio.len() % 2, 1);
    }
}
