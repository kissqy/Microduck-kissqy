//! Persistent dynamic-sound settings for the duckphone bridge.
//!
//! The phone and the debug console share one file, `/etc/duckphone/audio.json`. The director
//! reads a snapshot on every state frame, so a save applies without a restart. Missing or
//! broken files fall back to the defaults instead of keeping the bridge from starting.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{Value, json};

use crate::actions::ACTIONS;

pub const DEFAULT_PATH: &str = "/etc/duckphone/audio.json";

pub fn defaults() -> Value {
    json!({
        "version": 3,
        "idle": {
            "after_s": 30,
            "repeat_s": 300,
            "max_per_hour": 12,
            "gesture": true,
            "library": ACTIONS,
        },
        "fall": {
            "repeat_s": 5,
            "max_repeats": 6,
            "tail_s": 60,
        },
        "tilt": {
            "deg": 30,
            "repeat_s": 10,
        },
        "actions": {
            "takeover": true,
            "handback": true,
            "skill_start": true,
            "skill_end": true,
            "enable": true,
            "refusal": true,
        },
        "alerts": {
            "fall": true,
            "tilt": true,
            "battery": true,
            "motor": true,
            "cpu": true,
            "loop": true,
            "bus": true,
        },
        "advanced": {
            "min_gap_s": 1.5,
            "manual_hold_s": 1.5,
            "battery_low_pct": 25,
            "battery_critical_pct": 15,
            "motor_warm_c": 50,
            "motor_hot_c": 60,
            "cpu_hot_c": 85,
            "loop_min_hz": 45,
            "loop_low_s": 3,
            "bus_error_count": 3,
        },
    })
}

enum Cast {
    Int,
    Float,
}

struct Number {
    section: &'static str,
    key: &'static str,
    cast: Cast,
    low: f64,
    high: f64,
}

const NUMBERS: [Number; 18] = [
    Number {
        section: "idle",
        key: "after_s",
        cast: Cast::Float,
        low: 5.0,
        high: 3600.0,
    },
    Number {
        section: "idle",
        key: "repeat_s",
        cast: Cast::Float,
        low: 5.0,
        high: 3600.0,
    },
    Number {
        section: "idle",
        key: "max_per_hour",
        cast: Cast::Int,
        low: 1.0,
        high: 60.0,
    },
    Number {
        section: "fall",
        key: "repeat_s",
        cast: Cast::Float,
        low: 2.0,
        high: 30.0,
    },
    Number {
        section: "fall",
        key: "max_repeats",
        cast: Cast::Int,
        low: 1.0,
        high: 20.0,
    },
    Number {
        section: "fall",
        key: "tail_s",
        cast: Cast::Float,
        low: 10.0,
        high: 600.0,
    },
    Number {
        section: "tilt",
        key: "deg",
        cast: Cast::Float,
        low: 10.0,
        high: 60.0,
    },
    Number {
        section: "tilt",
        key: "repeat_s",
        cast: Cast::Float,
        low: 5.0,
        high: 120.0,
    },
    Number {
        section: "advanced",
        key: "min_gap_s",
        cast: Cast::Float,
        low: 0.2,
        high: 10.0,
    },
    Number {
        section: "advanced",
        key: "manual_hold_s",
        cast: Cast::Float,
        low: 0.0,
        high: 10.0,
    },
    Number {
        section: "advanced",
        key: "battery_low_pct",
        cast: Cast::Float,
        low: 5.0,
        high: 50.0,
    },
    Number {
        section: "advanced",
        key: "battery_critical_pct",
        cast: Cast::Float,
        low: 1.0,
        high: 30.0,
    },
    Number {
        section: "advanced",
        key: "motor_warm_c",
        cast: Cast::Float,
        low: 30.0,
        high: 80.0,
    },
    Number {
        section: "advanced",
        key: "motor_hot_c",
        cast: Cast::Float,
        low: 40.0,
        high: 100.0,
    },
    Number {
        section: "advanced",
        key: "cpu_hot_c",
        cast: Cast::Float,
        low: 60.0,
        high: 110.0,
    },
    Number {
        section: "advanced",
        key: "loop_min_hz",
        cast: Cast::Float,
        low: 20.0,
        high: 49.0,
    },
    Number {
        section: "advanced",
        key: "loop_low_s",
        cast: Cast::Float,
        low: 1.0,
        high: 30.0,
    },
    Number {
        section: "advanced",
        key: "bus_error_count",
        cast: Cast::Int,
        low: 1.0,
        high: 20.0,
    },
];

const BOOLS: [(&str, &str); 14] = [
    ("idle", "gesture"),
    ("actions", "takeover"),
    ("actions", "handback"),
    ("actions", "skill_start"),
    ("actions", "skill_end"),
    ("actions", "enable"),
    ("actions", "refusal"),
    ("alerts", "fall"),
    ("alerts", "tilt"),
    ("alerts", "battery"),
    ("alerts", "motor"),
    ("alerts", "cpu"),
    ("alerts", "loop"),
    ("alerts", "bus"),
];

pub struct AudioSettings {
    path: Option<PathBuf>,
    config: Mutex<Value>,
}

impl AudioSettings {
    pub fn new(path: Option<PathBuf>) -> Self {
        let path = path.filter(|p| !p.as_os_str().is_empty());
        let config = load(path.as_deref());
        Self {
            path,
            config: Mutex::new(config),
        }
    }

    pub fn snapshot(&self) -> Value {
        self.config.lock().unwrap().clone()
    }

    pub fn update(&self, patch: &Value) -> Result<Value, String> {
        if !patch.is_object() {
            return Err("配置必须是对象".into());
        }
        let mut config = self.config.lock().unwrap();
        *config = merge(&config, patch);
        save(self.path.as_deref(), &config);
        Ok(config.clone())
    }

    pub fn reset(&self) -> Value {
        let mut config = self.config.lock().unwrap();
        *config = defaults();
        save(self.path.as_deref(), &config);
        config.clone()
    }
}

fn load(path: Option<&Path>) -> Value {
    let Some(path) = path else {
        return defaults();
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return defaults(),
        Err(e) => {
            tracing::warn!(error = %e, "动态声音配置读取失败，使用默认值");
            return defaults();
        }
    };
    let raw = match serde_json::from_str::<Value>(&text) {
        Ok(value) => value,
        Err(e) => {
            tracing::warn!(error = %e, "动态声音配置读取失败，使用默认值");
            return defaults();
        }
    };
    if !raw.is_object() {
        tracing::warn!("动态声音配置不是对象，使用默认值");
        return defaults();
    }
    merge(&defaults(), &raw)
}

fn merge(base: &Value, patch: &Value) -> Value {
    let mut out = base.clone();
    out["version"] = json!(3);

    for spec in &NUMBERS {
        let Some(incoming) = patch.get(spec.section).and_then(Value::as_object) else {
            continue;
        };
        let Some(value) = incoming.get(spec.key).and_then(number) else {
            continue;
        };
        let clamped = value.clamp(spec.low, spec.high);
        out[spec.section][spec.key] = match spec.cast {
            Cast::Int => json!(clamped.trunc() as i64),
            Cast::Float => json!(clamped),
        };
    }

    for (section, key) in BOOLS {
        if let Some(value) = patch
            .get(section)
            .and_then(Value::as_object)
            .and_then(|object| object.get(key))
            .and_then(Value::as_bool)
        {
            out[section][key] = json!(value);
        }
    }

    if let Some(value) = patch
        .get("idle")
        .and_then(Value::as_object)
        .and_then(|object| object.get("library"))
    {
        out["idle"]["library"] = json!(pick_library(value));
    }

    // A repeat shorter than the first prompt would make the cadence collapse.
    let after = out["idle"]["after_s"].as_f64().unwrap_or(30.0);
    let repeat = out["idle"]["repeat_s"].as_f64().unwrap_or(300.0);
    out["idle"]["repeat_s"] = json!(repeat.max(after));
    out
}

/// Known action names, in protocol order, without duplicates.
fn pick_library(value: &Value) -> Vec<String> {
    let Some(items) = value.as_array() else {
        return ACTIONS.iter().map(|s| s.to_string()).collect();
    };
    let picked: Vec<String> = items
        .iter()
        .filter_map(Value::as_str)
        .filter(|name| ACTIONS.contains(name))
        .map(str::to_string)
        .collect();
    let chosen: Vec<String> = ACTIONS
        .iter()
        .filter(|name| picked.iter().any(|p| p == *name))
        .map(|name| name.to_string())
        .collect();
    if chosen.is_empty() {
        ACTIONS.iter().map(|s| s.to_string()).collect()
    } else {
        chosen
    }
}

/// A JSON number, not a boolean. Booleans are not numbers in this config, and Python's
/// `isinstance(value, bool)` check exists exactly to keep `true` out of a level.
fn number(value: &Value) -> Option<f64> {
    if value.is_boolean() {
        return None;
    }
    value.as_f64().filter(|v| v.is_finite())
}

fn save(path: Option<&Path>, config: &Value) {
    let Some(path) = path else {
        return;
    };
    if let Some(parent) = path.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            tracing::warn!(error = %e, "动态声音配置保存失败");
            return;
        }
    }
    let body = match serde_json::to_string_pretty(config) {
        Ok(text) => text + "\n",
        Err(e) => {
            tracing::warn!(error = %e, "动态声音配置序列化失败");
            return;
        }
    };
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    let written = (|| -> std::io::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(body.as_bytes())?;
        file.sync_all()?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    })();
    if let Err(e) = written {
        tracing::warn!(error = %e, "动态声音配置保存失败");
        let _ = std::fs::remove_file(&tmp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_have_the_documented_shape() {
        let config = defaults();
        assert_eq!(config["version"], 3);
        assert_eq!(config["idle"]["after_s"], 30);
        assert_eq!(config["idle"]["library"], json!(ACTIONS));
    }

    #[test]
    fn a_patch_is_clamped_and_typed() {
        let settings = AudioSettings::new(None);
        let config = settings
            .update(&json!({"idle": {"after_s": 45, "max_per_hour": 999}}))
            .unwrap();
        assert_eq!(config["idle"]["after_s"], 45.0);
        assert_eq!(config["idle"]["max_per_hour"], 60);
        // repeat_s is dragged up to the new first prompt.
        assert_eq!(config["idle"]["repeat_s"], 300.0);
    }

    #[test]
    fn a_boolean_is_not_a_number() {
        let settings = AudioSettings::new(None);
        let config = settings
            .update(&json!({"idle": {"after_s": true}}))
            .unwrap();
        assert_eq!(config["idle"]["after_s"], 30);
    }

    #[test]
    fn library_keeps_protocol_order_and_drops_unknown_names() {
        let settings = AudioSettings::new(None);
        let config = settings
            .update(&json!({"idle": {"library": ["quack", "moonwalk", "look_up"]}}))
            .unwrap();
        assert_eq!(config["idle"]["library"], json!(["look_up", "quack"]));
    }

    #[test]
    fn reset_returns_the_defaults() {
        let settings = AudioSettings::new(None);
        settings.update(&json!({"idle": {"after_s": 45}})).unwrap();
        assert_eq!(settings.reset()["idle"]["after_s"], 30);
    }

    #[test]
    fn a_broken_file_falls_back_to_defaults() {
        let dir = std::env::temp_dir().join(format!("duckwebd-audio-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("audio.json");
        std::fs::write(&path, "{not json").unwrap();
        let settings = AudioSettings::new(Some(path.clone()));
        assert_eq!(settings.snapshot()["idle"]["after_s"], 30);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
