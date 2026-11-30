//! The page's `state` frame: a deliberate subset of `robotd`'s state and health.
//!
//! The page does not read `robot.state` directly — that frame carries joints, targets, odometry
//! and more at 20 Hz, and the phone draws a handful of numbers. This is the same trim the Python
//! bridge did, so `static/app.js` needs no change.

use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::bridge::Bridge;

impl Bridge {
    /// Serialise one `state` message. Called at the state stream's rate and once a second for
    /// health, so it stays allocation-light and never blocks on a slow client — the broadcast
    /// channel drops for laggards instead.
    pub fn snapshot(&self) -> String {
        let frame = self.state.read().unwrap().clone().unwrap_or(Value::Null);
        let health = self.health.read().unwrap().clone();
        let online = self.online.load(Ordering::Relaxed);
        let readonly = self.readonly.load(Ordering::Relaxed);
        let padd = self.padd.load(Ordering::Relaxed);
        let dynamic_sound = self.dynamic_sound.load(Ordering::Relaxed);
        let version = self.version.read().unwrap().clone();
        let ro_reason = self.ro_reason.read().unwrap().clone();

        let movement = frame.get("move");
        let safety = frame.get("safety");
        let control = frame.get("loop");

        let requested = scaled(movement.and_then(|m| m.get("requested")), 3, 3);
        let applied = scaled(movement.and_then(|m| m.get("applied")), 3, 3);
        let head = scaled(frame.get("head"), 4, 2);
        let lim: Vec<String> = movement
            .and_then(|m| m.get("limited_by"))
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();

        let battery = health.get("battery");
        let bat = match (
            battery.and_then(|b| b.get("volts")).and_then(Value::as_f64),
            battery
                .and_then(|b| b.get("percent"))
                .and_then(Value::as_f64),
        ) {
            (Some(volts), Some(percent)) => json!([trim(volts, 2), trim(percent, 1)]),
            _ => Value::Null,
        };
        let temp = health
            .get("motors")
            .and_then(|m| m.get("max_c"))
            .and_then(Value::as_f64)
            .map(|v| trim(v, 1));
        let cpu = health
            .get("cpu_temp_c")
            .and_then(Value::as_f64)
            .map(|v| trim(v, 1));
        let errors = health
            .get("bus")
            .and_then(|b| b.get("consecutive_errors"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0) as i64;

        let mut hz = control
            .and_then(|c| c.get("hz"))
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        if hz == 0.0 {
            // The stream's rate is zero for the first second after robotd starts; health knows
            // the windowed figure.
            if let Some(achieved) = health
                .get("control_loop")
                .and_then(|c| c.get("achieved_hz"))
                .and_then(Value::as_f64)
            {
                hz = achieved;
            }
        }

        let mut out = json!({
            "t": "state",
            "ts": now_ts(),
            "ok": online,
            "mv": requested,
            "ap": applied,
            "lim": lim,
            "head": head,
            "pol": frame.get("policy").and_then(Value::as_str).unwrap_or("held"),
            "limp": safety
                .and_then(|s| s.get("limp"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            "fall": safety
                .and_then(|s| s.get("fallen"))
                .and_then(Value::as_bool)
                .unwrap_or(false),
            "hz": trim(hz, 2),
            "missed": control
                .and_then(|c| c.get("missed"))
                .and_then(Value::as_u64)
                .unwrap_or(0),
            "tilt": trim(tilt_from_gravity(safety.and_then(|s| s.get("gravity"))), 1),
            "padd": padd,
            "paddCanStop": self.padd_can_stop(),
            "dyn": dynamic_sound,
            "robotd": version,
            "ro": readonly,
            "roReason": ro_reason,
            "bat": bat,
            "temp": temp,
            "cpu": cpu,
            "err": errors,
        });

        // Only present while an action runs: two null fields on every 20 Hz frame are not worth
        // the bytes, and the page treats absence as "no action".
        if let Some(act) = frame.get("act").and_then(Value::as_str) {
            out["act"] = Value::String(act.to_string());
            out["actIdle"] = Value::Bool(
                frame
                    .get("actIdle")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            );
        }

        serde_json::to_string(&out).unwrap_or_else(|_| "{}".into())
    }
}

/// `n` numbers from a JSON array, each rounded to `digits`. Missing entries stay zero, which is
/// what the page draws for an unknown command.
fn scaled(value: Option<&Value>, n: usize, digits: u32) -> Vec<f64> {
    let mut out = vec![0.0; n];
    if let Some(items) = value.and_then(Value::as_array) {
        for (i, item) in items.iter().take(n).enumerate() {
            if let Some(x) = item.as_f64() {
                out[i] = trim(x, digits);
            }
        }
    }
    out
}

fn trim(value: f64, digits: u32) -> f64 {
    let p = 10f64.powi(digits as i32);
    (value * p).round() / p
}

/// Degrees away from upright, from `safety.gravity` (upright ≈ `[0, 0, -1]`).
fn tilt_from_gravity(gravity: Option<&Value>) -> f64 {
    let mut g = [0.0f64; 3];
    if let Some(items) = gravity.and_then(Value::as_array) {
        for (i, item) in items.iter().take(3).enumerate() {
            if let Some(x) = item.as_f64() {
                g[i] = x;
            }
        }
    }
    let norm = (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt();
    if norm <= 1e-6 {
        return 0.0;
    }
    (-g[2] / norm).clamp(-1.0, 1.0).acos().to_degrees()
}

fn now_ts() -> f64 {
    let d = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    trim(d.as_secs_f64(), 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upright_gravity_is_zero_tilt() {
        assert_eq!(tilt_from_gravity(Some(&json!([0.0, 0.0, -1.0]))), 0.0);
    }

    #[test]
    fn sideways_gravity_is_ninety_degrees() {
        let tilt = tilt_from_gravity(Some(&json!([-1.0, 0.0, 0.0])));
        assert!((tilt - 90.0).abs() < 1e-9, "{tilt}");
    }

    #[test]
    fn missing_gravity_is_zero_not_nan() {
        assert_eq!(tilt_from_gravity(None), 0.0);
        assert_eq!(tilt_from_gravity(Some(&json!([0.0, 0.0, 0.0]))), 0.0);
    }
}
