use anyhow::{Context, Result};
use serde::Deserialize;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_ENV: &str = "/home/duck/duckvoice/env";
const DEFAULT_SOCKET: &str = "/run/duckvoice/control.sock";
const DEFAULT_STATE: &str = "/home/duck/duckvoice/state.json";
const DEFAULT_ROBOT_SOCKET: &str = "/run/robotd.sock";
const DEFAULT_DENY_WAV: &str = "/home/duck/duckvoice/prompts/motion-deny.wav";
/// `configd` 的偏好文件；`robotd` 启动时也读同一个键，决定要不要播旧的 greet。
const DEFAULT_ROBOT_CONFIG: &str = "/var/lib/robot/config/config.json";

#[derive(Debug, Clone)]
pub struct TtsConfig {
    pub api_key: String,
    pub resource_id: String,
    pub speaker: String,
    pub endpoint: String,
}

#[derive(Debug, Clone)]
pub struct AsrConfig {
    pub api_key: String,
    pub resource_id: String,
    pub endpoint: String,
}

#[derive(Debug, Clone)]
pub struct LlmConfig {
    pub api_key: String,
    pub model: String,
    pub base_url: String,
}

/// 端到端实时语音 3.0（Seeduplex）。
#[derive(Debug, Clone)]
pub struct RealtimeConfig {
    pub api_key: String,
    pub speaker: String,
    pub endpoint: String,
    pub resource_id: String,
}

/// 语音动作执行器的配置；`enabled == false` 时 duckvoice 完全不接触 robotd。
#[derive(Debug, Clone)]
pub struct MotionConfig {
    pub enabled: bool,
    pub socket_path: PathBuf,
    pub vx: f64,
    pub vy: f64,
    pub vyaw: f64,
    pub pulse_ms: u64,
    pub max_ms: u64,
    pub continuous_max_ms: u64,
    pub deny_wav: String,
    pub update_marker: PathBuf,
    pub native_journal: PathBuf,
    pub pad_mapping: PathBuf,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub env_path: PathBuf,
    pub socket_path: PathBuf,
    pub state_path: PathBuf,
    /// 开机是否直接进入交互式语音（打开麦克风、播唤醒提示音）。
    ///
    /// 来自 `configd` 的偏好文件；`robotd` 启动时读同一个键，决定是否跳过旧的 greet。
    pub startup_interactive: bool,
    pub tts: TtsConfig,
    pub asr: AsrConfig,
    pub llm: LlmConfig,
    pub realtime: RealtimeConfig,
    pub motion: MotionConfig,
}

/// 只给前端和日志看的视图：不包含任何 Key。
#[derive(Debug, Clone, Serialize)]
pub struct ConfigView {
    pub tts: bool,
    pub asr: bool,
    pub llm: bool,
    pub realtime: bool,
    pub motion: bool,
    pub speaker: String,
    pub model: String,
    pub missing: Vec<String>,
}

impl Config {
    pub fn load() -> Result<Self> {
        Self::load_from(PathBuf::from(
            std::env::var("DUCKVOICE_ENV").unwrap_or_else(|_| DEFAULT_ENV.to_string()),
        ))
    }

    pub fn load_from(env_path: PathBuf) -> Result<Self> {
        let values = read_env(&env_path)
            .with_context(|| format!("read {}", env_path.display()))?;

        let tts_api_key = values.get("VOLC_TTS_API_KEY").cloned().unwrap_or_default();
        let asr_api_key = values.get("VOLC_ASR_API_KEY").cloned().unwrap_or_default();
        let llm_api_key = values.get("ARK_API_KEY").cloned().unwrap_or_default();

        Ok(Self {
            env_path,
            socket_path: PathBuf::from(
                std::env::var("DUCKVOICE_SOCKET").unwrap_or_else(|_| DEFAULT_SOCKET.to_string()),
            ),
            state_path: PathBuf::from(
                std::env::var("DUCKVOICE_STATE").unwrap_or_else(|_| DEFAULT_STATE.to_string()),
            ),
            startup_interactive: startup_interactive(Path::new(
                &std::env::var("DUCKVOICE_ROBOT_CONFIG")
                    .unwrap_or_else(|_| DEFAULT_ROBOT_CONFIG.to_string()),
            )),
            tts: TtsConfig {
                api_key: tts_api_key,
                resource_id: value(&values, "VOLC_TTS_RESOURCE_ID", "seed-tts-2.0"),
                speaker: values.get("VOLC_TTS_SPEAKER").cloned().unwrap_or_default(),
                endpoint: value(
                    &values,
                    "VOLC_TTS_ENDPOINT",
                    "https://openspeech.bytedance.com/api/v3/tts/unidirectional",
                ),
            },
            asr: AsrConfig {
                api_key: asr_api_key,
                resource_id: value(&values, "VOLC_ASR_RESOURCE_ID", "volc.seedasr.auc"),
                endpoint: value(
                    &values,
                    "VOLC_ASR_ENDPOINT",
                    "https://openspeech.bytedance.com/api/v3/auc/bigmodel/recognize/flash",
                ),
            },
            llm: LlmConfig {
                api_key: llm_api_key,
                model: value(&values, "ARK_MODEL", "doubao-seed-2-1-lite-260915"),
                base_url: value(
                    &values,
                    "ARK_BASE_URL",
                    "https://ark.cn-beijing.volces.com/api/v3",
                ),
            },
            realtime: RealtimeConfig {
                // 实时语音需要单独开通商品；未单独配置时回退到语音 Key。
                api_key: values
                    .get("VOLC_REALTIME_API_KEY")
                    .filter(|value| !value.is_empty())
                    .or_else(|| values.get("VOLC_TTS_API_KEY"))
                    .cloned()
                    .unwrap_or_default(),
                speaker: values
                    .get("VOLC_REALTIME_SPEAKER")
                    .filter(|value| !value.is_empty())
                    .or_else(|| values.get("VOLC_TTS_SPEAKER"))
                    .cloned()
                    .unwrap_or_default(),
                endpoint: value(
                    &values,
                    "VOLC_REALTIME_ENDPOINT",
                    "wss://openspeech.bytedance.com/api/v3/duplex/realtime/dialogue",
                ),
                // 2.0 端点的 resource id 固定为 volc.speech.dialog；3.0 留空即可。
                resource_id: values
                    .get("VOLC_REALTIME_RESOURCE_ID")
                    .cloned()
                    .unwrap_or_default(),
            },
            motion: MotionConfig {
                // 默认开启；部署回归时可用 DUCKVOICE_MOTION=off 回到旧行为。
                enabled: flag(&values, "DUCKVOICE_MOTION"),
                socket_path: PathBuf::from(
                    values
                        .get("DUCKVOICE_ROBOT_SOCKET")
                        .cloned()
                        .unwrap_or_else(|| DEFAULT_ROBOT_SOCKET.to_string()),
                ),
                vx: number(&values, "DUCKVOICE_WALK_VX", 0.12),
                vy: number(&values, "DUCKVOICE_WALK_VY", 0.08),
                vyaw: number(&values, "DUCKVOICE_WALK_VYAW", 0.5),
                pulse_ms: number(&values, "DUCKVOICE_WALK_PULSE_MS", 1000),
                max_ms: number(&values, "DUCKVOICE_WALK_MAX_MS", 1500),
                continuous_max_ms: number(&values, "DUCKVOICE_WALK_CONTINUOUS_MAX_MS", 8000),
                deny_wav: value(&values, "DUCKVOICE_MOTION_DENY_WAV", DEFAULT_DENY_WAV),
                update_marker: PathBuf::from("/run/microduck-updater/installing"),
                native_journal: PathBuf::from(
                    "/var/lib/microduck-helper/native-update/journal.json",
                ),
                pad_mapping: PathBuf::from("/run/padd/mapping-state.json"),
            },
        })
    }

    /// 缺哪些必填项，只返回变量名，不碰值。
    pub fn missing(&self) -> Vec<&'static str> {
        let mut missing = Vec::new();
        if self.tts.api_key.is_empty() {
            missing.push("VOLC_TTS_API_KEY");
        }
        if self.tts.speaker.is_empty() {
            missing.push("VOLC_TTS_SPEAKER");
        }
        if self.asr.api_key.is_empty() {
            missing.push("VOLC_ASR_API_KEY");
        }
        if self.llm.api_key.is_empty() {
            missing.push("ARK_API_KEY");
        }
        if self.llm.model.is_empty() {
            missing.push("ARK_MODEL");
        }
        missing
    }

    pub fn view(&self) -> ConfigView {
        ConfigView {
            tts: !self.tts.api_key.is_empty() && !self.tts.speaker.is_empty(),
            asr: !self.asr.api_key.is_empty(),
            llm: !self.llm.api_key.is_empty() && !self.llm.model.is_empty(),
            realtime: !self.realtime.api_key.is_empty() && !self.realtime.speaker.is_empty(),
            motion: self.motion.enabled,
            speaker: self.tts.speaker.clone(),
            model: self.llm.model.clone(),
            missing: self.missing().iter().map(|name| name.to_string()).collect(),
        }
    }
}

/// 读 `configd` 的偏好：缺文件、坏文件或没有这个键都按“开”处理。
fn startup_interactive(path: &Path) -> bool {
    #[derive(Deserialize)]
    struct Preference {
        #[serde(default)]
        voice_startup_interactive: Option<bool>,
    }

    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Preference>(&text).ok())
        .and_then(|preference| preference.voice_startup_interactive)
        .unwrap_or(true)
}

fn value(values: &BTreeMap<String, String>, key: &str, fallback: &str) -> String {    values
        .get(key)
        .filter(|value| !value.is_empty())
        .cloned()
        .unwrap_or_else(|| fallback.to_string())
}

/// 开关型配置：缺省开；`off`/`0`/`false`/`no` 视为关闭。
fn flag(values: &BTreeMap<String, String>, key: &str) -> bool {
    !matches!(
        values
            .get(key)
            .map(|value| value.trim().to_ascii_lowercase())
            .as_deref(),
        Some("off") | Some("0") | Some("false") | Some("no")
    )
}

fn number<T: std::str::FromStr>(
    values: &BTreeMap<String, String>,
    key: &str,
    fallback: T,
) -> T {
    values
        .get(key)
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(fallback)
}

fn read_env(path: &PathBuf) -> Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    let text = fs::read_to_string(path)?;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, raw)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        values.insert(key.to_string(), unquote(raw.trim()).to_string());
    }
    Ok(values)
}

fn unquote(raw: &str) -> &str {
    for quote in ['"', '\''] {
        if raw.len() >= 2 && raw.starts_with(quote) && raw.ends_with(quote) {
            return &raw[1..raw.len() - 1];
        }
    }
    raw
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_env(content: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "duckvoice-env-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let mut file = fs::File::create(&path).unwrap();
        file.write_all(content.as_bytes()).unwrap();
        path
    }

    #[test]
    fn parses_comments_quotes_and_defaults() {
        let path = temp_env(
            "# comment\nVOLC_TTS_API_KEY=\"abc\"\nVOLC_TTS_SPEAKER='xiaoxue'\nVOLC_ASR_API_KEY=a\nARK_API_KEY=k\n",
        );
        let config = Config::load_from(path.clone()).unwrap();
        assert_eq!(config.tts.api_key, "abc");
        assert_eq!(config.tts.speaker, "xiaoxue");
        assert_eq!(config.tts.resource_id, "seed-tts-2.0");
        assert_eq!(config.asr.resource_id, "volc.seedasr.auc");
        assert_eq!(config.llm.api_key, "k");
        assert!(config.missing().is_empty());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn reports_missing_names_only() {
        let path = temp_env("VOLC_TTS_API_KEY=secret\n");
        let config = Config::load_from(path.clone()).unwrap();
        let missing = config.missing();
        assert!(missing.contains(&"VOLC_TTS_SPEAKER"));
        assert!(missing.contains(&"VOLC_ASR_API_KEY"));
        assert!(!missing.contains(&"VOLC_TTS_API_KEY"));
        let view = serde_json::to_string(&config.view()).unwrap();
        assert!(!view.contains("secret"));
        let _ = fs::remove_file(path);
    }

    #[test]
    fn startup_interactive_defaults_on_and_reads_the_preference() {
        let missing = std::env::temp_dir().join(format!(
            "duckvoice-missing-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        assert!(startup_interactive(&missing));

        let path = temp_env(r#"{"voice_startup_interactive": false}"#);
        assert!(!startup_interactive(&path));
        let _ = fs::remove_file(path);
    }
}
