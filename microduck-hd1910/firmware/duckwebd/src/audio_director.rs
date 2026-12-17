//! Event-driven sounds for the duckphone bridge.
//!
//! The bridge already receives the 20 Hz robot state and the 1 Hz health, so the director can
//! decide when a sound is worth playing without touching `robotd`. It never plays over a manual
//! button press: manual sounds call [`Director::note_manual`] and the director suppresses its own
//! social sounds for a moment.
//!
//! Priorities are small integers: 0 is a safety alarm, 2 an action acknowledgement, 3 social or
//! idle. Manual playback is outside this module and always wins except against P0.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use tokio::sync::Notify;

use crate::actions::{self, ACTIONS};
use crate::audio_settings::AudioSettings;
use crate::bridge::{Bridge, sound_tag};
use crate::session::Sessions;

const P0: i32 = 0;
const P1: i32 = 2;
const P2: i32 = 3;

/// Policies that are not a scripted skill. A skill deliberately tilts or tumbles the body, which
/// is not a fall.
const BASE_POLICIES: [&str; 5] = ["", "walk", "held", "homing", "limp"];

struct Play {
    tag: String,
    trigger: String,
    priority: i32,
    action: Option<String>,
}

struct Core {
    last_enabled: bool,
    last_trigger: HashMap<String, f64>,
    last_play: f64,
    manual_until: f64,
    last_input: f64,
    idle_sent: bool,
    idle_next: f64,
    idle_times: Vec<f64>,
    last_idle_action: Option<String>,
    last_policy: String,
    fall: bool,
    fall_at: f64,
    fall_clear_at: f64,
    fall_count: i32,
    fall_next: f64,
    tilt_next: f64,
    batt_low_armed: bool,
    batt_crit: bool,
    batt_next: f64,
    hz_low_since: Option<f64>,
    rng: u64,
}

impl Core {
    fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u64)
            .unwrap_or(1)
            | 1;
        Self {
            last_enabled: false,
            last_trigger: HashMap::new(),
            last_play: 0.0,
            manual_until: 0.0,
            last_input: now(),
            idle_sent: false,
            idle_next: 0.0,
            idle_times: Vec::new(),
            last_idle_action: None,
            last_policy: String::new(),
            fall: false,
            fall_at: 0.0,
            fall_clear_at: 0.0,
            fall_count: 0,
            fall_next: 0.0,
            tilt_next: 0.0,
            batt_low_armed: true,
            batt_crit: false,
            batt_next: 0.0,
            hz_low_since: None,
            rng: seed,
        }
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }
}

pub struct Director {
    bridge: Arc<Bridge>,
    sessions: Arc<Sessions>,
    settings: Arc<AudioSettings>,
    core: Mutex<Core>,
    /// One slot, latest wins: a queued chirp is worthless once a louder event has arrived.
    pending: Mutex<Option<Play>>,
    notify: Notify,
}

impl Director {
    pub fn new(bridge: Arc<Bridge>, sessions: Arc<Sessions>, settings: Arc<AudioSettings>) -> Self {
        Self {
            bridge,
            sessions,
            settings,
            core: Mutex::new(Core::new()),
            pending: Mutex::new(None),
            notify: Notify::new(),
        }
    }

    pub fn start(self: &Arc<Self>) {
        let this = Arc::clone(self);
        tokio::spawn(async move { this.worker().await });

        let this = Arc::clone(self);
        let mut states = self.bridge.subscribe();
        tokio::spawn(async move {
            loop {
                match states.recv().await {
                    Ok(text) => {
                        if let Ok(state) = serde_json::from_str::<Value>(&text) {
                            this.on_state(&state);
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
        });
    }

    /// Any drive/head/command/button means the robot is not idle.
    pub fn note_input(&self) {
        let mut core = self.core.lock().unwrap();
        self.note_input_locked(&mut core);
    }

    fn note_input_locked(&self, core: &mut Core) {
        core.last_input = now();
        core.idle_sent = false;
        core.idle_next = 0.0;
        // A user input always wins over a cute idle movement.
        self.bridge.cancel_action();
    }

    /// A manual sound was just requested; give it the floor.
    pub fn note_manual(&self) {
        let hold = self.settings.snapshot()["advanced"]["manual_hold_s"]
            .as_f64()
            .unwrap_or(1.5);
        let mut core = self.core.lock().unwrap();
        core.manual_until = now() + hold;
        self.note_input_locked(&mut core);
    }

    pub fn on_event(&self, kind: &str, on: Option<bool>) {
        let cfg = self.settings.snapshot();
        let mut core = self.core.lock().unwrap();
        match kind {
            "driver_start" => {
                self.note_input_locked(&mut core);
                if flag(&cfg, "actions", "takeover") {
                    self.submit(&mut core, &cfg, "greet", "L2", P1, 60.0, None);
                }
            }
            "driver_end" => {
                if flag(&cfg, "actions", "handback") {
                    self.submit(&mut core, &cfg, "coo", "L3", P2, 30.0, None);
                }
            }
            "enable" => {
                self.note_input_locked(&mut core);
                if flag(&cfg, "actions", "enable") {
                    if on.unwrap_or(false) {
                        self.submit(&mut core, &cfg, "greet", "A2", P1, 5.0, None);
                    } else {
                        self.submit(&mut core, &cfg, "coo", "A3", P1, 5.0, None);
                    }
                }
            }
            "refusal" => {
                if flag(&cfg, "actions", "refusal") {
                    self.submit(&mut core, &cfg, "inquire", "A8", P1, 3.0, None);
                }
            }
            _ => {}
        }
    }

    pub fn on_state(&self, s: &Value) {
        let cfg = self.settings.snapshot();
        let now = now();
        let mut core = self.core.lock().unwrap();

        let on = self.bridge.dynamic_sound();
        if on != core.last_enabled {
            core.last_enabled = on;
            if on {
                // Don't greet with an idle sound the instant it is switched on.
                self.note_input_locked(&mut core);
            } else {
                *self.pending.lock().unwrap() = None;
                self.bridge.cancel_action();
            }
        }
        if !on || s.get("ro").and_then(Value::as_bool).unwrap_or(false) {
            return;
        }

        self.check_policy(&mut core, &cfg, s, now);
        let policy = s.get("pol").and_then(Value::as_str).unwrap_or("");
        // A skill deliberately tilts or tumbles the body; that is not a fall. Battery,
        // temperature and bus alarms still run.
        let in_skill = !policy.is_empty() && !BASE_POLICIES.contains(&policy);
        self.check_alarms(&mut core, &cfg, s, now, in_skill);
        self.check_idle(&mut core, &cfg, s, now);
    }

    fn check_policy(&self, core: &mut Core, cfg: &Value, s: &Value, _now: f64) {
        let policy = s.get("pol").and_then(Value::as_str).unwrap_or("");
        let previous = std::mem::replace(&mut core.last_policy, policy.to_string());
        let was_skill = !previous.is_empty() && !BASE_POLICIES.contains(&previous.as_str());
        let is_skill = !policy.is_empty() && !BASE_POLICIES.contains(&policy);
        if is_skill && !was_skill {
            // A skill is user activity; the idle timer starts when it ends.
            self.note_input_locked(core);
            if flag(cfg, "actions", "skill_start") {
                self.submit(core, cfg, "chirp", "A4", P1, 2.0, None);
            }
        } else if was_skill && !is_skill {
            self.note_input_locked(core);
            if flag(cfg, "actions", "skill_end") {
                self.submit(core, cfg, "coo", "A5", P2, 2.0, None);
            }
        }
    }

    fn check_alarms(&self, core: &mut Core, cfg: &Value, s: &Value, now: f64, in_skill: bool) {
        let tilt = s.get("tilt").and_then(Value::as_f64).unwrap_or(0.0);
        let fall = s.get("fall").and_then(Value::as_bool).unwrap_or(false);
        let fall_cfg = &cfg["fall"];
        let tilt_cfg = &cfg["tilt"];

        if in_skill {
            // Do not latch or repeat fall/tilt while a skill runs. If the body is still down
            // after the skill ends, the next non-skill frame raises E1.
            core.fall_clear_at = 0.0;
        } else if flag(cfg, "alerts", "fall") && fall {
            core.fall_clear_at = 0.0;
            if !core.fall {
                core.fall = true;
                core.fall_at = now;
                core.fall_count = 1;
                core.fall_next = now + number(fall_cfg, "repeat_s", 5.0);
                self.submit(core, cfg, "alarm", "E1", P0, 0.0, None);
            } else if now >= core.fall_next {
                self.submit(core, cfg, "alarm", "E1", P0, 0.0, None);
                core.fall_count += 1;
                core.fall_next = now
                    + if core.fall_count < number(fall_cfg, "max_repeats", 6.0) as i32 {
                        number(fall_cfg, "repeat_s", 5.0)
                    } else {
                        number(fall_cfg, "tail_s", 60.0)
                    };
            }
        } else if flag(cfg, "alerts", "fall") && core.fall {
            // Fall detection flickers while the body is rolling or being pushed. Require two
            // quiet seconds before restarting the repeat cadence.
            if core.fall_clear_at == 0.0 {
                core.fall_clear_at = now;
            } else if now - core.fall_clear_at >= 2.0 {
                core.fall = false;
                core.fall_clear_at = 0.0;
                if now - core.fall_at >= 3.0 {
                    self.submit(core, cfg, "coo", "E9", P2, 10.0, None);
                }
            }
        }

        // `tilt_next` is a cooldown, not a latch reset: a brief dip below the threshold must
        // not let the next frame alarm again.
        if flag(cfg, "alerts", "tilt")
            && !in_skill
            && !fall
            && tilt >= number(tilt_cfg, "deg", 30.0)
            && now >= core.tilt_next
        {
            self.submit(core, cfg, "alarm", "E2", P0, 0.0, None);
            core.tilt_next = now + number(tilt_cfg, "repeat_s", 10.0);
        }

        let advanced = &cfg["advanced"];
        if let Some(percent) = battery_percent(s) {
            let low = number(advanced, "battery_low_pct", 25.0);
            let crit = number(advanced, "battery_critical_pct", 15.0);
            if flag(cfg, "alerts", "battery") {
                if percent < crit {
                    if !core.batt_crit {
                        core.batt_crit = true;
                        core.batt_next = now + 60.0;
                        self.submit(core, cfg, "alarm", "E4", P0, 0.0, None);
                    } else if now >= core.batt_next {
                        core.batt_next = now + 60.0;
                        self.submit(core, cfg, "alarm", "E4", P0, 0.0, None);
                    }
                } else {
                    if percent >= crit + 3.0 {
                        core.batt_crit = false;
                    }
                    if percent < low && core.batt_low_armed {
                        core.batt_low_armed = false;
                        self.submit(core, cfg, "inquire", "E3", P1, 600.0, None);
                    } else if percent >= low + 3.0 {
                        core.batt_low_armed = true;
                    }
                }
            }
        }

        if let Some(temp) = s.get("temp").and_then(Value::as_f64) {
            if flag(cfg, "alerts", "motor") {
                if temp >= number(advanced, "motor_hot_c", 60.0) {
                    self.submit(core, cfg, "alarm", "E5", P0, 60.0, None);
                } else if temp >= number(advanced, "motor_warm_c", 50.0) {
                    self.submit(core, cfg, "inquire", "E5w", P1, 120.0, None);
                }
            }
        }

        if let Some(cpu) = s.get("cpu").and_then(Value::as_f64) {
            if flag(cfg, "alerts", "cpu") && cpu >= number(advanced, "cpu_hot_c", 85.0) {
                self.submit(core, cfg, "alarm", "E6", P1, 300.0, None);
            }
        }

        let hz = s.get("hz").and_then(Value::as_f64).unwrap_or(0.0);
        if flag(cfg, "alerts", "loop") && hz > 0.0 && hz < number(advanced, "loop_min_hz", 45.0) {
            match core.hz_low_since {
                None => core.hz_low_since = Some(now),
                Some(since) if now - since >= number(advanced, "loop_low_s", 3.0) => {
                    self.submit(core, cfg, "alarm", "E7", P1, 60.0, None);
                }
                Some(_) => {}
            }
        } else {
            core.hz_low_since = None;
        }

        if let Some(errors) = s.get("err").and_then(Value::as_f64) {
            if flag(cfg, "alerts", "bus") && errors >= number(advanced, "bus_error_count", 3.0) {
                self.submit(core, cfg, "alarm", "E8", P0, 30.0, None);
            }
        }
    }

    fn check_idle(&self, core: &mut Core, cfg: &Value, s: &Value, now: f64) {
        let idle_cfg = &cfg["idle"];
        let policy = s.get("pol").and_then(Value::as_str).unwrap_or("");
        let eligible = self.sessions.driver().is_some()
            && !s.get("limp").and_then(Value::as_bool).unwrap_or(false)
            && !s.get("fall").and_then(Value::as_bool).unwrap_or(false)
            && s.get("tilt").and_then(Value::as_f64).unwrap_or(0.0)
                < number(&cfg["tilt"], "deg", 30.0)
            && (policy == "walk" || policy == "held");
        if !eligible {
            core.idle_sent = false;
            core.idle_next = 0.0;
            return;
        }

        let after = number(idle_cfg, "after_s", 30.0);
        let repeat = number(idle_cfg, "repeat_s", 300.0);
        let max_per_hour = number(idle_cfg, "max_per_hour", 12.0) as usize;
        let idle = now - core.last_input;
        if !core.idle_sent {
            if idle >= after {
                tracing::info!(idle, policy, "空闲达到阈值");
                core.idle_sent = true;
                core.idle_next = now + repeat;
                core.idle_times.retain(|t| now - t < 3600.0);
                if core.idle_times.len() < max_per_hour {
                    core.idle_times.push(now);
                    self.submit_idle(core, cfg, policy, true);
                }
            }
        } else if now >= core.idle_next {
            core.idle_next = now + repeat;
            core.idle_times.retain(|t| now - t < 3600.0);
            if core.idle_times.len() < max_per_hour {
                core.idle_times.push(now);
                self.submit_idle(core, cfg, policy, false);
            }
        }
    }

    fn submit_idle(&self, core: &mut Core, cfg: &Value, policy: &str, first: bool) {
        if flag(cfg, "idle", "gesture") {
            if let Some(name) = self.pick_idle_action(core, cfg, policy) {
                let tag = actions::action_sound(&name).unwrap_or("coo");
                tracing::info!(%name, policy, "空闲动作选择");
                self.submit(core, cfg, tag, &format!("IA:{name}"), P2, 0.0, Some(name));
                return;
            }
        }
        // No action available (gesture off, or policy not walk): the sound-only cadence.
        let (tag, trigger) = if first {
            ("coo", "I1")
        } else {
            ("inquire", "I2")
        };
        self.submit(core, cfg, tag, trigger, P2, 0.0, None);
    }

    fn pick_idle_action(&self, core: &mut Core, cfg: &Value, policy: &str) -> Option<String> {
        let mut names: Vec<String> = cfg["idle"]["library"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .filter(|name| ACTIONS.contains(name))
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        if names.is_empty() {
            names = ACTIONS.iter().map(|s| s.to_string()).collect();
        }
        // Every action in the table requires walking; a future one that does not gets its own
        // predicate rather than being silently allowed.
        if policy != "walk" {
            names.clear();
        }
        if names.is_empty() {
            return None;
        }
        if names.len() > 1 {
            if let Some(last) = &core.last_idle_action {
                names.retain(|name| name != last);
            }
        }
        let index = (core.next_rand() % names.len() as u64) as usize;
        let name = names[index].clone();
        core.last_idle_action = Some(name.clone());
        Some(name)
    }

    fn submit(
        &self,
        core: &mut Core,
        cfg: &Value,
        tag: &str,
        trigger: &str,
        priority: i32,
        cooldown: f64,
        action: Option<String>,
    ) {
        if !self.bridge.dynamic_sound() {
            return;
        }
        let now = now();
        if priority > P0 && now < core.manual_until {
            return;
        }
        if cooldown > 0.0 {
            if let Some(last) = core.last_trigger.get(trigger) {
                if now - last < cooldown {
                    return;
                }
            }
        }
        if priority >= P1 && now - core.last_play < number(&cfg["advanced"], "min_gap_s", 1.5) {
            return;
        }
        core.last_trigger.insert(trigger.to_string(), now);

        if priority == P0 {
            // A safety alarm should not be accompanied by a cute movement.
            self.bridge.cancel_action();
        }

        let request = Play {
            tag: tag.to_string(),
            trigger: trigger.to_string(),
            priority,
            action,
        };
        let mut pending = self.pending.lock().unwrap();
        if pending
            .as_ref()
            .map(|current| priority <= current.priority)
            .unwrap_or(true)
        {
            *pending = Some(request);
            self.notify.notify_one();
        }
    }

    async fn worker(self: Arc<Self>) {
        loop {
            self.notify.notified().await;
            let Some(request) = self.pending.lock().unwrap().take() else {
                continue;
            };
            if !self.bridge.dynamic_sound() {
                continue;
            }
            if request.priority > P0 && now() < self.core.lock().unwrap().manual_until {
                continue;
            }

            let Some(tag) = sound_tag(&request.tag) else {
                continue;
            };
            match self.bridge.sound(tag, None).await {
                Ok(value)
                    if value
                        .get("accepted")
                        .and_then(Value::as_bool)
                        .unwrap_or(true) =>
                {
                    self.core.lock().unwrap().last_play = now();
                    tracing::info!(
                        tag = %request.tag,
                        trigger = %request.trigger,
                        priority = request.priority,
                        "动态声音"
                    );
                    if let Some(action) = request.action {
                        // The director has already made the sound the gesture belongs to, so
                        // the gesture is played silent.
                        if let Err(e) = self.bridge.action(Some(action.clone()), true, false).await
                        {
                            tracing::info!(%action, error = %e, "空闲动作未执行");
                        }
                    }
                }
                Ok(value) => {
                    tracing::info!(
                        tag = %request.tag,
                        reason = value.get("reason").and_then(|v| v.as_str()).unwrap_or(""),
                        "动态声音被拒绝"
                    );
                }
                Err(e) => tracing::info!(tag = %request.tag, error = %e, "动态声音失败"),
            }
        }
    }
}

fn now() -> f64 {
    crate::session::now_ms() as f64 / 1000.0
}

fn flag(cfg: &Value, section: &str, key: &str) -> bool {
    cfg.get(section)
        .and_then(Value::as_object)
        .and_then(|object| object.get(key))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn number(cfg: &Value, key: &str, default: f64) -> f64 {
    cfg.get(key).and_then(Value::as_f64).unwrap_or(default)
}

fn battery_percent(state: &Value) -> Option<f64> {
    let battery = state.get("bat")?.as_array()?;
    battery.get(1)?.as_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn director() -> Director {
        let bridge = Arc::new(Bridge::new(
            true,
            std::path::PathBuf::from("/nonexistent/robotd.sock"),
        ));
        let sessions = Arc::new(Sessions::new());
        let settings = Arc::new(AudioSettings::new(None));
        Director::new(bridge, sessions, settings)
    }

    #[test]
    fn nothing_is_queued_while_disabled() {
        let director = director();
        director.on_event("driver_start", None);
        assert!(director.pending.lock().unwrap().is_none());
    }

    #[test]
    fn enabling_is_the_documented_default_on_moment() {
        let director = director();
        let state = serde_json::json!({
            "pol": "walk", "limp": false, "fall": false, "tilt": 0.0,
            "ro": false, "dyn": true,
        });
        director.bridge.set_dynamic_sound(true);
        director.on_state(&state);
        assert!(director.core.lock().unwrap().last_enabled);
    }

    #[test]
    fn a_manual_sound_holds_the_floor() {
        let director = director();
        director.bridge.set_dynamic_sound(true);
        director.note_manual();
        assert!(director.core.lock().unwrap().manual_until > now());
    }

    #[test]
    fn a_p0_alarm_survives_the_manual_hold() {
        let director = director();
        director.bridge.set_dynamic_sound(true);
        director.note_manual();
        {
            let mut core = director.core.lock().unwrap();
            let cfg = director.settings.snapshot();
            director.submit(&mut core, &cfg, "alarm", "E1", P0, 0.0, None);
        }
        assert!(director.pending.lock().unwrap().is_some());
    }

    #[test]
    fn a_skill_policy_is_not_a_fall_context() {
        assert!(!BASE_POLICIES.contains(&"roulade"));
        assert!(BASE_POLICIES.contains(&"walk"));
    }
}
