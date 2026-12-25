//! What `btd` itself knows about the connections to the services that own the answers.
//!
//! The pool and the one-shot question moved to `duck-bridge`: the LAN phone page's backend
//! forwards to the same sockets, with the same timeouts, and a second copy would drift. What
//! stays here is the one thing that is BLE's rather than a forwarder's: the name it advertises.

pub use duck_bridge::{Pool, Sockets, ask};

/// What to advertise the robot as.
///
/// The name belongs to `configd` (`architecture.md` §4.1) — an SDK should not have to go through
/// Bluetooth to set it — so `btd` asks rather than decides. Here rather than in `bluez` so the
/// crate's entry point has the same shape off-Linux, where there is no radio to advertise on.
#[derive(Debug, Clone)]
pub struct NameChoice {
    /// `--name`, which pins the advertised name and turns reconciliation off. Bench use: it exists
    /// so a board can be given a known name without touching its stored config.
    pub pinned: Option<String>,
    /// Used when `configd` cannot be reached. `btd` is on the recovery path and must answer when
    /// the rest of the robot does not (`systemd/btd.service`), so an unreachable `configd` costs
    /// the derived name and nothing more.
    pub fallback: String,
}
