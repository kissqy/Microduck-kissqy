//! The policy bar: every biped slot, what fills it, and whether it can run.
//!
//! `robot.policies` is what `robotd` will actually accept `robot.do` for, so it decides `ready`;
//! the static table below decides order, wording, and what happens after a tap. The result is
//! cached for a few seconds because opening the bar and opening it again is one user action.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::bridge::Bridge;

const CACHE: Duration = Duration::from_secs(3);

/// Where the installed policy packages live. Read for display names only; a package that cannot
/// be read is shown by its slot name rather than dropped, because the slot is what `robotd`
/// actually reports.
const MODEL_DIR_CANDIDATES: [&str; 2] = [
    "/opt/robot/feetech-ft5-r5/models",
    "/opt/robot/daemon/current/models",
];

/// The biped slots, in the order the bar shows them. `walk` is the resting state — nothing is
/// sent to get back to it. `dur` is display only; the bridge never times anything out.
struct Slot {
    slot: &'static str,
    short: &'static str,
    label: &'static str,
    kind: &'static str,
    skill: Option<&'static str>,
    dur: f64,
}

const SLOTS: [Slot; 6] = [
    Slot {
        slot: "walk",
        short: "行走",
        label: "行走／保持",
        kind: "walk",
        skill: None,
        dur: 0.0,
    },
    Slot {
        slot: "sitstand",
        short: "坐下/站起",
        label: "坐下／站起",
        kind: "latch",
        skill: Some("sit_toggle"),
        dur: 0.0,
    },
    Slot {
        slot: "ground_pick",
        short: "拾取",
        label: "地面捡取",
        kind: "oneshot",
        skill: Some("ground_pick"),
        dur: 2.8,
    },
    Slot {
        slot: "kick_left",
        short: "左脚踢",
        label: "左脚踢球",
        kind: "oneshot",
        skill: Some("kick_left"),
        dur: 0.5,
    },
    Slot {
        slot: "kick_right",
        short: "右脚踢",
        label: "右脚踢球",
        kind: "oneshot",
        skill: Some("kick_right"),
        dur: 0.5,
    },
    Slot {
        slot: "roulade",
        short: "前滚翻",
        label: "前滚翻",
        kind: "oneshot",
        skill: Some("roulade"),
        dur: 1.0,
    },
];

/// Skills robotd publishes in `skills` but that have no slot of their own.
struct SkillMeta {
    name: &'static str,
    short: &'static str,
    label: &'static str,
    dur: f64,
}

const SKILL_META: [SkillMeta; 1] = [SkillMeta {
    name: "crouch",
    short: "深蹲",
    label: "深蹲",
    dur: 4.5,
}];

fn slot_skill(skill: &str) -> bool {
    SLOTS.iter().any(|slot| slot.skill == Some(skill))
}

/// The names `robot.do` answers to without a `robot.policies` read.
fn built_in_skill(skill: &str) -> bool {
    slot_skill(skill) || SKILL_META.iter().any(|meta| meta.name == skill)
}

pub struct Policies {
    cache: Mutex<Option<(Instant, Value)>>,
    model_dir: RwLock<Option<String>>,
    /// What `robot.do` answered to the last time the bar was read. A policy installed after
    /// this page was written needs no code change.
    skills: RwLock<HashSet<String>>,
}

impl Policies {
    pub fn new() -> Self {
        Self {
            cache: Mutex::new(None),
            model_dir: RwLock::new(None),
            skills: RwLock::new(HashSet::new()),
        }
    }

    /// The bar payload. `fresh` skips the cache after anything that changes it.
    pub async fn get(&self, bridge: &Bridge, fresh: bool) -> Value {
        if !fresh {
            if let Some((at, payload)) = self.cache.lock().unwrap().as_ref() {
                if at.elapsed() < CACHE {
                    return payload.clone();
                }
            }
        }

        let payload = match bridge.policies().await {
            Ok(report) => {
                let skills = report
                    .get("skills")
                    .and_then(Value::as_array)
                    .map(|items| {
                        items
                            .iter()
                            .filter_map(|s| s.as_str().map(str::to_string))
                            .collect()
                    })
                    .unwrap_or_default();
                *self.skills.write().unwrap() = skills;
                self.build(&report)
            }
            Err(e) => json!({
                "ok": false,
                "reason": e,
                "chips": [],
                "mode": "",
                "sitting": Value::Null,
            }),
        };
        *self.cache.lock().unwrap() = Some((Instant::now(), payload.clone()));
        payload
    }

    /// One `robot.do`. The robot returns to walk by itself afterwards.
    pub async fn run_skill(&self, bridge: &Bridge, skill: &str) -> Result<Value, String> {
        let known = built_in_skill(skill) || self.skills.read().unwrap().contains(skill);
        if !known {
            return Ok(json!({ "accepted": false, "reason": format!("不支持的策略：{skill}") }));
        }
        let result = bridge.do_skill(skill.to_string()).await?;
        self.get(bridge, true).await;
        Ok(result)
    }

    fn build(&self, report: &Value) -> Value {
        let mut model_dir = self.model_dir.read().unwrap().clone();
        if model_dir.is_none() {
            let found = MODEL_DIR_CANDIDATES
                .iter()
                .find(|dir| Path::new(dir).is_dir())
                .map(|dir| dir.to_string());
            *self.model_dir.write().unwrap() = found.clone();
            model_dir = found;
        }

        let empty = Vec::new();
        let rows = report
            .get("slots")
            .and_then(Value::as_array)
            .unwrap_or(&empty);
        let mut by_slot = std::collections::HashMap::new();
        for row in rows {
            if let Some(slot) = row.get("slot").and_then(Value::as_str) {
                by_slot.insert(slot, row);
            }
        }

        let mut chips = Vec::new();
        for meta in &SLOTS {
            let Some(row) = by_slot.get(meta.slot) else {
                continue;
            };
            let path = row.get("path").and_then(Value::as_str);
            // `walk` always resolves (every other slot falls back to it); the rest are only
            // runnable when they actually hold a file.
            let ready = if meta.kind == "walk" {
                true
            } else {
                path.is_some()
            };
            let (name, desc) = package_display_name(model_dir.as_deref(), path);
            chips.push(json!({
                "slot": meta.slot,
                "short": meta.short,
                "label": meta.label,
                "kind": meta.kind,
                "skill": meta.skill,
                "dur": meta.dur,
                "ready": ready,
                "name": if name.is_empty() { meta.label.to_string() } else { name },
                "desc": desc,
                "error": row.get("error").and_then(Value::as_str),
            }));
        }

        let covered: HashSet<&str> = SLOTS.iter().filter_map(|slot| slot.skill).collect();
        if let Some(skills) = report.get("skills").and_then(Value::as_array) {
            for skill in skills.iter().filter_map(Value::as_str) {
                if covered.contains(skill) {
                    continue;
                }
                let meta = SKILL_META.iter().find(|meta| meta.name == skill);
                let label = meta.map(|m| m.label).unwrap_or(skill);
                chips.push(json!({
                    "slot": skill,
                    "short": meta.map(|m| m.short).unwrap_or(label),
                    "label": label,
                    "kind": "oneshot",
                    "skill": skill,
                    "dur": meta.map(|m| m.dur).unwrap_or(0.0),
                    "ready": true,
                    "name": label,
                    "desc": "",
                    "error": Value::Null,
                }));
            }
        }

        json!({
            "ok": true,
            "mode": report.get("mode").and_then(Value::as_str).unwrap_or(""),
            "homed": report.get("homed").cloned().unwrap_or(Value::Null),
            "sitting": report.get("sitting").cloned().unwrap_or(Value::Null),
            "chips": chips,
        })
    }
}

impl Default for Policies {
    fn default() -> Self {
        Self::new()
    }
}

/// `(轮数标签, 说明)` for one `.onnx`, from the package it sits in.
fn package_display_name(model_dir: Option<&str>, path: Option<&str>) -> (String, String) {
    let (Some(_), Some(path)) = (model_dir, path) else {
        return (String::new(), String::new());
    };
    let folder = Path::new(path).parent();
    let name = folder
        .and_then(|dir| std::fs::read_to_string(dir.join("model-info.json")).ok())
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|info| {
            info.get("name")
                .and_then(Value::as_str)
                .map(|s| s.trim().chars().take(60).collect::<String>())
        })
        .unwrap_or_default();
    let desc = folder
        .and_then(|dir| std::fs::read_to_string(dir.join("manifest.json")).ok())
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .and_then(|info| {
            info.get("description")
                .and_then(Value::as_str)
                .map(|s| s.trim().chars().take(90).collect::<String>())
        })
        .unwrap_or_default();
    (name, desc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_names_are_the_slot_table() {
        assert!(built_in_skill("sit_toggle"));
        assert!(built_in_skill("roulade"));
        assert!(built_in_skill("crouch"));
        assert!(!built_in_skill("self_destruct"));
    }

    #[test]
    fn walk_sends_nothing() {
        assert!(
            SLOTS
                .iter()
                .find(|s| s.slot == "walk")
                .unwrap()
                .skill
                .is_none()
        );
    }

    #[test]
    fn missing_package_metadata_falls_back_to_the_slot_label() {
        let policies = Policies::new();
        let payload = policies.build(&json!({
            "mode": "walk",
            "slots": [
                {"slot": "walk", "path": null, "error": null},
                {"slot": "kick_right", "path": null, "error": null},
            ],
        }));
        let chips = payload["chips"].as_array().unwrap();
        assert_eq!(chips.len(), 2);
        assert_eq!(chips[0]["slot"], "walk");
        assert!(chips[0]["ready"].as_bool().unwrap(), "walk 总是可用");
        assert_eq!(chips[0]["name"], "行走／保持");
        assert!(!chips[1]["ready"].as_bool().unwrap());
        assert_eq!(chips[1]["dur"], 0.5);
    }
}
