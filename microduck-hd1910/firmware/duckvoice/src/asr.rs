use crate::config::AsrConfig;
use anyhow::{anyhow, bail, Context, Result};
use base64::Engine as _;
use serde_json::{json, Value};
use std::time::Duration;

pub trait Asr: Send {
    fn transcribe(&self, pcm: &[i16]) -> Result<String>;
}

/// 没有 Key 或排查链路时使用，保证状态机仍可跑。
pub struct FakeAsr;

impl Asr for FakeAsr {
    fn transcribe(&self, _pcm: &[i16]) -> Result<String> {
        Ok("今天天气怎么样？".to_string())
    }
}

/// 豆包「录音文件识别 2.0」Flash：一次请求直接返回。
pub struct FlashAsr {
    config: AsrConfig,
    timeout: Duration,
}

impl FlashAsr {
    pub fn new(config: AsrConfig) -> Self {
        let timeout = std::env::var("DUCKVOICE_ASR_TIMEOUT_S")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(20);
        Self {
            config,
            timeout: Duration::from_secs(timeout),
        }
    }
}

impl Asr for FlashAsr {
    fn transcribe(&self, pcm: &[i16]) -> Result<String> {
        if pcm.is_empty() {
            bail!("empty audio");
        }
        let wav = wav_bytes(pcm);
        let body = json!({
            "user": {"uid": "duckvoice"},
            "audio": {
                "data": base64::engine::general_purpose::STANDARD.encode(wav),
                "format": "wav",
                "rate": 16_000,
                "bits": 16,
                "channel": 1
            },
            "request": {"model_name": "bigmodel", "enable_punc": true}
        });
        let request = ureq::post(&self.config.endpoint)
            .set("Content-Type", "application/json")
            .set("X-Api-Key", &self.config.api_key)
            .set("X-Api-Resource-Id", &self.config.resource_id)
            .set("X-Api-Request-Id", &uuid::Uuid::new_v4().to_string())
            .set("X-Api-Sequence", "-1")
            .timeout(self.timeout);
        let response = match request.send_json(body) {
            Ok(response) => response,
            Err(ureq::Error::Status(code, response)) => {
                let body = response.into_string().unwrap_or_default();
                bail!("asr http {code}: {}", truncate(&body));
            }
            Err(error) => return Err(anyhow!(error)).context("asr request"),
        };
        let status = response
            .header("X-Api-Status-Code")
            .unwrap_or_default()
            .to_string();
        let raw = response.into_string().context("read asr body")?;
        if !status.is_empty() && status != "20000000" {
            bail!("asr status {status}: {}", truncate(&raw));
        }
        let value: Value = serde_json::from_str(&raw).context("asr json")?;
        extract_text(&value)
    }
}

fn extract_text(value: &Value) -> Result<String> {
    let text = match value.pointer("/result/text") {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(|item| item.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join(""),
        Some(_) => bail!("unexpected result.text type"),
        None => bail!("asr response has no result.text"),
    };
    let text = text.trim().to_string();
    if text.is_empty() {
        bail!("asr returned empty text");
    }
    Ok(text)
}

fn wav_bytes(pcm: &[i16]) -> Vec<u8> {
    let data_len = (pcm.len() * 2) as u32;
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
    for sample in pcm {
        out.extend_from_slice(&sample.to_le_bytes());
    }
    out
}

fn truncate(text: &str) -> String {
    text.chars().take(200).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_string_text() {
        let value: Value = serde_json::from_str(
            r#"{"result":{"text":"今天天气怎么样？","utterances":[]}}"#,
        )
        .unwrap();
        assert_eq!(extract_text(&value).unwrap(), "今天天气怎么样？");
    }

    #[test]
    fn extracts_array_text() {
        let value: Value =
            serde_json::from_str(r#"{"result":{"text":[{"text":"你好"},{"text":"呀"}]}}"#).unwrap();
        assert_eq!(extract_text(&value).unwrap(), "你好呀");
    }

    #[test]
    fn rejects_empty_and_missing() {
        let empty: Value = serde_json::from_str(r#"{"result":{"text":"  "}}"#).unwrap();
        assert!(extract_text(&empty).is_err());
        let missing: Value = serde_json::from_str(r#"{"result":{}}"#).unwrap();
        assert!(extract_text(&missing).is_err());
    }

    #[test]
    fn wav_header_is_consistent() {
        let pcm = vec![1i16; 1600];
        let wav = wav_bytes(&pcm);
        assert_eq!(wav.len(), 44 + 3200);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 3200);
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 16_000);
    }
}
