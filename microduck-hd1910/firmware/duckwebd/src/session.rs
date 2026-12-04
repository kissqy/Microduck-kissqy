//! Who is driving. Exactly one page holds the wheel; every other page watches.
//!
//! The Python bridge kept a `Session` object per WebSocket and a `SessionManager` that pointed at
//! one of them. This is the same split, with one difference forced by axum: a session cannot
//! reach into another session's socket, so every connection carries an outbound queue that the
//! manager, the watchdog and the takeover path all write to. The connection task is the only
//! writer of its own sink.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::Instant;

use serde_json::json;
use tokio::sync::mpsc;

/// What a connection may do. Read-only sessions still receive state and may read policies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    Driver,
    Readonly,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Driver => "driver",
            Role::Readonly => "readonly",
        }
    }
}

/// One message on a connection's outbound queue. `Close` is how the watchdog ends a silent
/// session without holding a reference to the socket.
pub enum Outbound {
    Text(String),
    Close,
}

pub struct Session {
    pub id: u64,
    ip: String,
    hello_count: AtomicU32,
    name: RwLock<String>,
    role: RwLock<Role>,
    ready: AtomicBool,
    closed: AtomicBool,
    last_rx_ms: AtomicU64,
    last_drive_ms: AtomicU64,
    last_head_ms: AtomicU64,
    driving: AtomicBool,
    tx: mpsc::Sender<Outbound>,
}

impl Session {
    fn new(id: u64, ip: String, tx: mpsc::Sender<Outbound>) -> Self {
        Self {
            id,
            ip,
            hello_count: AtomicU32::new(0),
            name: RwLock::new("手机".into()),
            role: RwLock::new(Role::Readonly),
            ready: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            last_rx_ms: AtomicU64::new(now_ms()),
            last_drive_ms: AtomicU64::new(0),
            last_head_ms: AtomicU64::new(0),
            driving: AtomicBool::new(false),
            tx,
        }
    }

    pub fn name(&self) -> String {
        self.name.read().unwrap().clone()
    }

    /// The peer address, for the pairing failure buckets.
    pub fn ip(&self) -> &str {
        &self.ip
    }

    pub fn bump_hello(&self) -> u32 {
        self.hello_count.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn set_name(&self, name: String) {
        *self.name.write().unwrap() = name;
    }

    pub fn role(&self) -> Role {
        *self.role.read().unwrap()
    }

    pub fn set_role(&self, role: Role) {
        *self.role.write().unwrap() = role;
    }

    pub fn ready(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    pub fn set_ready(&self) {
        self.ready.store(true, Ordering::Relaxed);
    }

    pub fn closed(&self) -> bool {
        self.closed.load(Ordering::Relaxed)
    }

    pub fn mark_closed(&self) {
        self.closed.store(true, Ordering::Relaxed);
    }

    pub fn touch_rx(&self) {
        self.last_rx_ms.store(now_ms(), Ordering::Relaxed);
    }

    pub fn last_rx(&self) -> u64 {
        self.last_rx_ms.load(Ordering::Relaxed)
    }

    pub fn last_drive(&self) -> u64 {
        self.last_drive_ms.load(Ordering::Relaxed)
    }

    pub fn set_last_drive(&self, at: u64) {
        self.last_drive_ms.store(at, Ordering::Relaxed);
    }

    pub fn last_head(&self) -> u64 {
        self.last_head_ms.load(Ordering::Relaxed)
    }

    pub fn set_last_head(&self, at: u64) {
        self.last_head_ms.store(at, Ordering::Relaxed);
    }

    pub fn driving(&self) -> bool {
        self.driving.load(Ordering::Relaxed)
    }

    pub fn set_driving(&self, driving: bool) {
        self.driving.store(driving, Ordering::Relaxed);
    }

    /// Queue one text frame. A page that is behind misses frames rather than stalling the
    /// manager; the next frame it draws is current anyway.
    pub fn send_text(&self, text: impl Into<String>) {
        if self.closed() {
            return;
        }
        if self.tx.try_send(Outbound::Text(text.into())).is_err() {
            tracing::debug!(session = self.id, "出站队列已满，丢弃一帧");
        }
    }

    /// Ask the connection task to close. Used by the session timeout, where the watchdog has no
    /// access to the socket itself.
    pub fn request_close(&self) {
        self.mark_closed();
        let _ = self.tx.try_send(Outbound::Close);
    }
}

#[derive(Default)]
struct Inner {
    sessions: HashMap<u64, Arc<Session>>,
    driver: Option<u64>,
}

pub struct Sessions {
    inner: Mutex<Inner>,
    next_id: AtomicU64,
}

impl Sessions {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner::default()),
            next_id: AtomicU64::new(1),
        }
    }

    pub fn create(&self, ip: String, tx: mpsc::Sender<Outbound>) -> Arc<Session> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let session = Arc::new(Session::new(id, ip, tx));
        self.inner
            .lock()
            .unwrap()
            .sessions
            .insert(id, Arc::clone(&session));
        session
    }

    /// First hello takes the wheel; later ones watch until they ask for it.
    ///
    /// Mirrors Python's `claim`, including its quirk: a `hello` from the current driver answers
    /// `readonly` without demoting it, because the handshake is meant to run once.
    pub fn claim(&self, session: &Arc<Session>) -> Role {
        let mut inner = self.inner.lock().unwrap();
        if inner.driver.is_none() {
            inner.driver = Some(session.id);
            session.set_role(Role::Driver);
            return Role::Driver;
        }
        Role::Readonly
    }

    /// Hand the wheel to `session`, telling both sides. The old driver's head pose is an
    /// absolute intent that outlives it, so the caller neutralises the head before this.
    pub fn promote(&self, session: &Arc<Session>) {
        let others: Vec<Arc<Session>> = {
            let mut inner = self.inner.lock().unwrap();
            inner.driver = Some(session.id);
            session.set_role(Role::Driver);
            inner
                .sessions
                .values()
                .filter(|s| s.id != session.id)
                .cloned()
                .collect()
        };

        let name = session.name();
        for other in others {
            if other.role() == Role::Driver {
                other.set_role(Role::Readonly);
                other.send_text(
                    json!({
                        "t": "session",
                        "role": "readonly",
                        "reason": "已被另一台设备接管",
                        "driver": name,
                    })
                    .to_string(),
                );
            }
        }
        session.send_text(json!({ "t": "session", "role": "driver", "driver": name }).to_string());
    }

    /// Drop the session. Returns whether it was the driver, which is when the caller must stop
    /// the robot. Idempotent: the watchdog and the connection task can both call it.
    pub fn remove(&self, session: &Arc<Session>) -> bool {
        let mut inner = self.inner.lock().unwrap();
        if inner.sessions.remove(&session.id).is_none() {
            return false;
        }
        if inner.driver == Some(session.id) {
            inner.driver = None;
            true
        } else {
            false
        }
    }

    pub fn driver(&self) -> Option<Arc<Session>> {
        let inner = self.inner.lock().unwrap();
        inner.driver.and_then(|id| inner.sessions.get(&id).cloned())
    }

    /// The driver's name, or `""` — the shape `/api/status` reports with nobody at the wheel.
    pub fn driver_name(&self) -> String {
        self.driver().map(|s| s.name()).unwrap_or_default()
    }

    pub fn broadcast(&self, text: &str) {
        let targets: Vec<Arc<Session>> = {
            let inner = self.inner.lock().unwrap();
            inner
                .sessions
                .values()
                .filter(|s| s.ready())
                .cloned()
                .collect()
        };
        for session in targets {
            session.send_text(text);
        }
    }
}

impl Default for Sessions {
    fn default() -> Self {
        Self::new()
    }
}

/// Milliseconds on one clock, shared by sessions and the watchdog so their timestamps compare.
///
/// `Instant` rather than wall time: a board with no RTC steps its clock on first NTP sync, and a
/// deadline computed across that step is either an hour early or never.
pub fn now_ms() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(manager: &Sessions) -> Arc<Session> {
        let (tx, _rx) = mpsc::channel(8);
        manager.create("10.0.0.2".into(), tx)
    }

    #[test]
    fn the_first_session_drives_and_the_second_watches() {
        let manager = Sessions::new();
        let first = session(&manager);
        let second = session(&manager);
        assert_eq!(manager.claim(&first), Role::Driver);
        assert_eq!(manager.claim(&second), Role::Readonly);
        assert_eq!(manager.driver_name(), "手机");
    }

    #[test]
    fn takeover_demotes_the_old_driver() {
        let manager = Sessions::new();
        let first = session(&manager);
        let second = session(&manager);
        manager.claim(&first);
        manager.claim(&second);
        first.set_name("Mate".into());
        second.set_name("iPad".into());

        manager.promote(&second);

        assert_eq!(second.role(), Role::Driver);
        assert_eq!(first.role(), Role::Readonly);
        assert_eq!(manager.driver_name(), "iPad");
    }

    #[test]
    fn removing_the_driver_clears_the_wheel_and_removing_again_says_nothing() {
        let manager = Sessions::new();
        let first = session(&manager);
        manager.claim(&first);
        assert!(manager.remove(&first));
        assert!(!manager.remove(&first), "第二次移除不该再触发归零");
        assert!(manager.driver().is_none());
    }

    #[test]
    fn broadcast_only_reaches_paired_sessions() {
        let manager = Sessions::new();
        let (tx, mut rx) = mpsc::channel(8);
        let session = manager.create("10.0.0.2".into(), tx);
        manager.broadcast("before");
        assert!(rx.try_recv().is_err());

        session.set_ready();
        manager.broadcast("after");
        match rx.try_recv() {
            Ok(Outbound::Text(text)) => assert_eq!(text, "after"),
            _ => panic!("已配对的会话应当收到广播"),
        }
    }
}
