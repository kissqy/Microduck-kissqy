//! The six-digit pairing code.
//!
//! Off by default: the page has nowhere to type a code, so a bridge that demanded one would
//! strand every new phone. `--auth` turns it on, and then a device that has never paired may ask
//! once without spending a try; a guess costs one of five, and five within a minute locks that
//! address out for another minute.

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::Value;

use crate::session::now_ms;

const MAX_FAILURES: usize = 5;
const LOCK_SECONDS: f64 = 60.0;

pub enum Outcome {
    Ok,
    NeedToken,
    BadToken { remaining: usize },
    Locked { retry_after: f64 },
}

pub struct Pairing {
    enabled: bool,
    token: String,
    failures: Mutex<HashMap<String, VecDeque<f64>>>,
    locked_until: Mutex<HashMap<String, f64>>,
}

impl Pairing {
    pub fn new(path: Option<PathBuf>, enabled: bool) -> Self {
        let enabled = enabled && path.as_ref().is_some_and(|p| !p.as_os_str().is_empty());
        let token = if enabled {
            load_or_create(path.as_deref().unwrap())
        } else {
            String::new()
        };
        Self {
            enabled,
            token,
            failures: Mutex::new(HashMap::new()),
            locked_until: Mutex::new(HashMap::new()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn locked_for(&self, ip: &str) -> f64 {
        let until = self
            .locked_until
            .lock()
            .unwrap()
            .get(ip)
            .copied()
            .unwrap_or(0.0);
        let remaining = until - now();
        if remaining > 0.0 { remaining } else { 0.0 }
    }

    pub fn verify(&self, ip: &str, candidate: Option<&Value>) -> Outcome {
        if !self.enabled {
            return Outcome::Ok;
        }
        if self.locked_for(ip) > 0.0 {
            return Outcome::Locked {
                retry_after: self.locked_for(ip),
            };
        }
        let candidate = candidate.and_then(Value::as_str).unwrap_or("").trim();
        // A device that has never paired sends nothing. That is not a guess, so it must not
        // spend one of the five tries.
        if candidate.is_empty() {
            return Outcome::NeedToken;
        }
        if constant_time_eq(candidate, &self.token) {
            self.failures.lock().unwrap().remove(ip);
            return Outcome::Ok;
        }

        let now = now();
        let mut failures = self.failures.lock().unwrap();
        let bucket = failures.entry(ip.to_string()).or_default();
        while bucket.front().is_some_and(|t| now - t > LOCK_SECONDS) {
            bucket.pop_front();
        }
        bucket.push_back(now);
        if bucket.len() >= MAX_FAILURES {
            bucket.clear();
            self.locked_until
                .lock()
                .unwrap()
                .insert(ip.to_string(), now + LOCK_SECONDS);
            return Outcome::Locked {
                retry_after: LOCK_SECONDS,
            };
        }
        Outcome::BadToken {
            remaining: MAX_FAILURES - bucket.len(),
        }
    }
}

impl Default for Pairing {
    fn default() -> Self {
        Self::new(None, false)
    }
}

fn load_or_create(path: &std::path::Path) -> String {
    if let Ok(existing) = std::fs::read_to_string(path) {
        let existing = existing.trim();
        if !existing.is_empty() {
            return existing.to_string();
        }
    } else if !matches!(
        std::fs::metadata(path),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound
    ) {
        tracing::warn!("配对码文件不可读，本次使用临时配对码");
        return random_code();
    }

    let token = random_code();
    if let Some(parent) = path.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            tracing::warn!(error = %e, "配对码写入失败，本次使用临时配对码");
            return token;
        }
    }
    let result = (|| -> std::io::Result<()> {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;
        let mut file = std::fs::File::create(path)?;
        file.write_all(format!("{token}\n").as_bytes())?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        Ok(())
    })();
    if let Err(e) = result {
        tracing::warn!(error = %e, "配对码写入失败，本次使用临时配对码");
    }
    token
}

fn random_code() -> String {
    use std::io::Read;
    let mut bytes = [0u8; 4];
    let value = std::fs::File::open("/dev/urandom")
        .and_then(|mut file| {
            file.read_exact(&mut bytes)?;
            Ok(u32::from_le_bytes(bytes))
        })
        .unwrap_or_else(|_| now_ms() as u32);
    format!("{:06}", value % 1_000_000)
}

/// Same shape as `hmac.compare_digest`: one pass, no early exit on the first mismatch.
fn constant_time_eq(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0u8;
    for (a, b) in left.iter().zip(right) {
        diff |= a ^ b;
    }
    diff == 0
}

fn now() -> f64 {
    now_ms() as f64 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn pairing() -> Pairing {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "duckwebd-token-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        Pairing::new(Some(path), true)
    }

    #[test]
    fn disabled_pairing_accepts_anything() {
        let pairing = Pairing::new(None, false);
        assert!(matches!(pairing.verify("10.0.0.2", None), Outcome::Ok));
    }

    #[test]
    fn an_empty_candidate_does_not_spend_a_try() {
        let pairing = pairing();
        assert!(matches!(
            pairing.verify("10.0.0.2", None),
            Outcome::NeedToken
        ));
        assert!(matches!(
            pairing.verify("10.0.0.2", Some(&Value::String("   ".into()))),
            Outcome::NeedToken
        ));
    }

    #[test]
    fn five_guesses_lock_the_address() {
        let pairing = pairing();
        let bad = Value::String("000000".into());
        let mut last = Outcome::NeedToken;
        for _ in 0..MAX_FAILURES {
            last = pairing.verify("10.0.0.2", Some(&bad));
        }
        assert!(matches!(last, Outcome::Locked { .. }));
        assert!(pairing.locked_for("10.0.0.2") > 0.0);
        // The right code is refused while locked.
        assert!(matches!(
            pairing.verify("10.0.0.2", Some(&Value::String(pairing.token().into()))),
            Outcome::Locked { .. }
        ));
    }

    #[test]
    fn a_guess_elsewhere_is_its_own_bucket() {
        let pairing = pairing();
        let bad = Value::String("000000".into());
        for _ in 0..MAX_FAILURES {
            pairing.verify("10.0.0.2", Some(&bad));
        }
        assert!(matches!(
            pairing.verify("10.0.0.3", Some(&bad)),
            Outcome::BadToken { .. }
        ));
    }

    #[test]
    fn the_code_matches() {
        let pairing = pairing();
        let token = Value::String(pairing.token().into());
        assert!(matches!(
            pairing.verify("10.0.0.2", Some(&token)),
            Outcome::Ok
        ));
    }

    #[test]
    fn constant_time_compare_is_still_a_compare() {
        assert!(constant_time_eq("123456", "123456"));
        assert!(!constant_time_eq("123456", "123457"));
        assert!(!constant_time_eq("12345", "123456"));
    }
}
