use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// 会跨重启保留的状态；不含任何音频或对话内容。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Persisted {
    pub enabled: bool,
    pub onboarded: bool,
}

pub fn load(path: &Path) -> Persisted {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// 先写临时文件再 rename，避免掉电留下半个 JSON。
pub fn save(path: &Path, state: &Persisted) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("create {}", parent.display()))?;
    }
    let tmp = path.with_extension("json.tmp");
    {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .mode(0o600)
            .open(&tmp)
            .with_context(|| format!("open {}", tmp.display()))?;
        serde_json::to_writer(&mut file, state)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path).with_context(|| format!("rename {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let path = std::env::temp_dir().join(format!("duckvoice-state-{}", std::process::id()));
        let state = Persisted {
            enabled: true,
            onboarded: true,
        };
        save(&path, &state).unwrap();
        let loaded = load(&path);
        assert!(loaded.enabled && loaded.onboarded);
        let _ = fs::remove_file(path);
    }

    #[test]
    fn missing_file_is_default() {
        let loaded = load(Path::new("/nonexistent/duckvoice/state.json"));
        assert!(!loaded.enabled && !loaded.onboarded);
    }
}
