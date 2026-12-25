use crate::config::LlmConfig;
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::time::Duration;

/// 方案 6.2 的俏皮人设；不在代码里再拼业务规则。
pub const SYSTEM_PROMPT: &str = "你是桌面机器鸭「小悠」，住在 Microduck 机器人里。\n\
说话俏皮、轻快、有点小得意，但不油滑、不阴阳怪气、不卖萌过度。\n\n\
规则：\n\
1. 一次只说 1–2 句，最多 60 个汉字。\n\
2. 不知道就说不知道，不编造事实。\n\
3. 你不能承诺或执行任何动作（站、坐、走、转、跳），也不能假装自己动了。\n\
4. 不输出 Markdown、代码块、链接、列表。\n\
5. 遇到危险、成人、隐私内容，简短拒绝并换个轻松话题。";

pub const MAX_REPLY_CHARS: usize = 60;

pub trait Llm: Send {
    fn reply(&self, question: &str) -> Result<String>;
}

/// 没有 Key 或排查链路时使用，回复固定文本。
pub struct FakeLlm;

impl Llm for FakeLlm {
    fn reply(&self, _question: &str) -> Result<String> {
        Ok("本鸭掐指一算，今天适合出门晒太阳～".to_string())
    }
}

/// 方舟 OpenAI 兼容接口：非流式，关闭思考，限制输出长度。
pub struct ArkLlm {
    config: LlmConfig,
    timeout: Duration,
}

impl ArkLlm {
    pub fn new(config: LlmConfig) -> Self {
        let timeout = std::env::var("DUCKVOICE_LLM_TIMEOUT_S")
            .ok()
            .and_then(|value| value.parse::<u64>().ok())
            .unwrap_or(10);
        Self {
            config,
            timeout: Duration::from_secs(timeout),
        }
    }
}

impl Llm for ArkLlm {
    fn reply(&self, question: &str) -> Result<String> {
        let question = question.trim();
        if question.is_empty() {
            bail!("empty question");
        }
        let url = format!(
            "{}/chat/completions",
            self.config.base_url.trim_end_matches('/')
        );
        let body = json!({
            "model": self.config.model,
            "messages": [
                {"role": "system", "content": SYSTEM_PROMPT},
                {"role": "user", "content": question}
            ],
            "thinking": {"type": "disabled"},
            "temperature": 0.8,
            "max_tokens": 120,
            "stream": false
        });
        let request = ureq::post(&url)
            .set("Content-Type", "application/json")
            .set("Authorization", &format!("Bearer {}", self.config.api_key))
            .timeout(self.timeout);
        let response = match request.send_json(body) {
            Ok(response) => response,
            Err(ureq::Error::Status(code, response)) => {
                let body = response.into_string().unwrap_or_default();
                bail!("llm http {code}: {}", truncate(&body));
            }
            Err(error) => return Err(anyhow!(error)).context("llm request"),
        };
        let raw = response.into_string().context("read llm body")?;
        let value: Value = serde_json::from_str(&raw).context("llm json")?;
        extract_reply(&value).map(|text| sanitize(&text))
    }
}

fn extract_reply(value: &Value) -> Result<String> {
    let content = value
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .context("llm response has no message content")?;
    if content.trim().is_empty() {
        bail!("llm returned empty content");
    }
    Ok(content.to_string())
}

/// 去掉换行/Markdown 痕迹，再按 60 字截断，保证 TTS 不念格式符号。
fn sanitize(text: &str) -> String {
    let cleaned = text
        .replace(['\r', '\n', '\t'], " ")
        .replace("**", "")
        .replace(['`', '#'], "");
    let normalized = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = normalized.trim_matches(|ch| ch == '"' || ch == '「' || ch == '」');
    truncated(trimmed)
}

fn truncated(text: &str) -> String {
    let mut out: String = text.chars().take(MAX_REPLY_CHARS).collect();
    if text.chars().count() > MAX_REPLY_CHARS {
        // 截断处补一句收尾，避免 TTS 念到一半断气。
        out = out.trim_end().to_string();
        out.push('…');
    }
    out.trim().to_string()
}

fn truncate(text: &str) -> String {
    text.chars().take(200).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_openai_content() {
        let value: Value = serde_json::from_str(
            r#"{"choices":[{"message":{"role":"assistant","content":"嘿嘿，我在呢。"}}]}"#,
        )
        .unwrap();
        assert_eq!(extract_reply(&value).unwrap(), "嘿嘿，我在呢。");
    }

    #[test]
    fn rejects_missing_or_empty_content() {
        let missing: Value = serde_json::from_str(r#"{"choices":[]}"#).unwrap();
        assert!(extract_reply(&missing).is_err());
        let empty: Value =
            serde_json::from_str(r#"{"choices":[{"message":{"content":"  "}}]}"#).unwrap();
        assert!(extract_reply(&empty).is_err());
    }

    #[test]
    fn strips_markdown_and_newlines() {
        let text = "**你好呀**\n# 小鸭子\n会说「人话」。";
        assert_eq!(sanitize(text), "你好呀 小鸭子 会说「人话」。");
    }

    #[test]
    fn truncates_to_limit() {
        let long = "鸭".repeat(MAX_REPLY_CHARS + 10);
        let out = truncated(&long);
        assert_eq!(out.chars().count(), MAX_REPLY_CHARS + 1);
        assert!(out.ends_with('…'));
        let short = "鸭".repeat(5);
        assert_eq!(truncated(&short), short);
    }

    #[test]
    fn system_prompt_has_no_tools() {
        assert!(SYSTEM_PROMPT.contains("不能承诺或执行任何动作"));
        assert!(SYSTEM_PROMPT.contains("小悠"));
        assert!(!SYSTEM_PROMPT.contains("tool"));
    }
}
