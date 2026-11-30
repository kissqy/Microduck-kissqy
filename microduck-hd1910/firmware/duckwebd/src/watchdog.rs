//! Stops the robot when the driver goes quiet, and reaps dead sessions.
//!
//! The Python bridge ticked at 20 ms rather than 50 because the deadline is 250 ms and one tick
//! alone could add a fifth of it. The same tick and the same deadlines here.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use crate::bridge::Bridge;
use crate::session::{Sessions, now_ms};

pub const DRIVE_TIMEOUT_MS: u64 = 250;
pub const HEAD_TIMEOUT_MS: u64 = 250;
pub const SESSION_TIMEOUT_MS: u64 = 5_000;
const TICK: Duration = Duration::from_millis(20);

pub struct Watchdog {
    last_forward: AtomicU64,
    last_head: AtomicU64,
    head_active: AtomicBool,
}

impl Watchdog {
    pub fn new() -> Self {
        Self {
            last_forward: AtomicU64::new(0),
            last_head: AtomicU64::new(0),
            head_active: AtomicBool::new(false),
        }
    }

    pub fn mark_drive(&self) {
        self.last_forward.store(now_ms(), Ordering::Relaxed);
    }

    /// Refresh the head deadline; `active` says whether the last pose was off-neutral.
    pub fn mark_head(&self, active: bool) {
        self.last_head.store(now_ms(), Ordering::Relaxed);
        self.head_active.store(active, Ordering::Relaxed);
    }

    pub fn start(self: &Arc<Self>, sessions: Arc<Sessions>, bridge: Arc<Bridge>) {
        let this = Arc::clone(self);
        tokio::spawn(async move { this.run(sessions, bridge).await });
    }

    async fn run(&self, sessions: Arc<Sessions>, bridge: Arc<Bridge>) {
        let mut tick = tokio::time::interval(TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            tick.tick().await;

            // Only the driver is watched. A read-only page that closes its tab costs nothing,
            // and reaping it here would be a second authority for who is connected.
            let Some(driver) = sessions.driver() else {
                continue;
            };
            if driver.closed() {
                continue;
            }

            let now = now_ms();
            if now.saturating_sub(driver.last_rx()) > SESSION_TIMEOUT_MS {
                tracing::info!(session = driver.id, "会话超时，断开");
                driver.request_close();
                if sessions.remove(&driver) {
                    bridge.safe_stop().await;
                    tracing::info!("已归零（驾驶会话超时）");
                }
                continue;
            }

            if driver.driving()
                && now.saturating_sub(self.last_forward.load(Ordering::Relaxed)) > DRIVE_TIMEOUT_MS
            {
                driver.set_driving(false);
                tracing::info!("摇杆超时，已归零");
                if let Err(e) = bridge.stop().await {
                    tracing::warn!(error = %e, "看门狗归零失败");
                }
            }

            // `robotd` has no freshness gate on `robot.head`; an absolute pose would otherwise
            // outlive the page that asked for it.
            if self.head_active.load(Ordering::Relaxed)
                && now.saturating_sub(self.last_head.load(Ordering::Relaxed)) > HEAD_TIMEOUT_MS
            {
                self.head_active.store(false, Ordering::Relaxed);
                tracing::info!("头部意图超时，已回正");
                bridge.head_neutral();
            }
        }
    }
}

impl Default for Watchdog {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zero_head_does_not_arm_the_deadline() {
        let watchdog = Watchdog::new();
        watchdog.mark_head(false);
        assert!(!watchdog.head_active.load(Ordering::Relaxed));
    }

    #[test]
    fn a_held_head_arms_the_deadline() {
        let watchdog = Watchdog::new();
        watchdog.mark_head(true);
        assert!(watchdog.head_active.load(Ordering::Relaxed));
        assert!(now_ms().saturating_sub(watchdog.last_head.load(Ordering::Relaxed)) < 50);
    }
}
