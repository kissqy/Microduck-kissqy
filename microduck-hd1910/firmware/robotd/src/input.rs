//! Who owns the continuous inputs.
//!
//! `padd` and the phone page both stream velocity and head intents, and both keep a client-side
//! watchdog that re-sends a neutral frame when nobody is touching anything. Last-writer-wins on
//! those neutral frames is wrong: an idle gamepad would keep erasing a phone that is driving, and
//! an idle phone would erase the gamepad. What the robot needs is an *operator*: the source that
//! last started an input owns it until it lets go.
//!
//! This is deliberately not a per-frame "latest value wins". A source that is holding a stick
//! keeps sending, and it must keep winning over a second source that started holding earlier;
//! otherwise two held sticks alternate every frame. A *new* press (a source that has been neutral
//! for [`NEW_PRESS_GAP`]) may take over immediately, which is what makes switching from a dead
//! endpoint to a working one feel instant.
//!
//! Neutral frames are only meaningful to their owner. A non-owner's zero does not clear the
//! twist, does not cancel an action, and is not an instruction at all. (The one exception lives
//! with the caller: while the robot is already being asked to stand still, an idle frame may
//! refresh the deadman clock, so a robot that is simply standing does not report a deadman. It
//! cannot erase anything there, because there is nothing to erase.)

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A source that has been silent this long is no longer driving; the existing deadman has
/// already zeroed the twist by then.
pub const OWNER_TIMEOUT: Duration = Duration::from_millis(1000);

/// A gap this long between two active frames means the operator released and pressed again,
/// rather than simply holding. Known clients send at 20–50 Hz, so a held stick never looks new.
pub const NEW_PRESS_GAP: Duration = Duration::from_millis(150);

/// One robotd connection. `btd`, `padd` and the phone page each hold one connection for their
/// continuous stream, so equality is enough to tell them apart. `LEGACY` is for tests and for
/// request-form calls, which have no connection-wide input stream.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InputSource(pub u64);

impl InputSource {
    #[cfg(test)]
    pub const LEGACY: Self = Self(0);
}

#[derive(Default)]
struct SourceSlot {
    /// When this source last sent an *active* frame. `None` means neutral, which is also the
    /// state a source starts in — the first press needs no preceding zero.
    last_active: Option<Instant>,
}

#[derive(Default)]
struct Domain {
    owner: Option<InputSource>,
    owner_seen: Option<Instant>,
    sources: HashMap<InputSource, SourceSlot>,
}

impl Domain {
    /// `true` means the frame should be applied; `false` means it belongs to nobody and is
    /// dropped without touching the intent, the action, or the deadman.
    fn decide(&mut self, source: InputSource, active: bool, now: Instant) -> bool {
        if let (Some(owner), Some(seen)) = (self.owner, self.owner_seen)
            && now.duration_since(seen) > OWNER_TIMEOUT
        {
            // The owner stopped sending; the deadman has already zeroed the twist. Leave
            // `last_active` alone so a held stick still has to be released before it drives
            // again — an owner that vanished mid-stick must not resume on its next frame.
            self.owner = None;
            self.owner_seen = None;
            tracing::debug!(?owner, "input owner timed out");
        }

        let slot = self.sources.entry(source).or_default();
        if active {
            let new_press = slot
                .last_active
                .is_none_or(|at| now.duration_since(at) >= NEW_PRESS_GAP);
            slot.last_active = Some(now);

            if self.owner == Some(source) {
                self.owner_seen = Some(now);
                return true;
            }
            if !new_press {
                return false;
            }
            self.owner = Some(source);
            self.owner_seen = Some(now);
            tracing::debug!(?source, "input owner changed");
            true
        } else {
            slot.last_active = None;
            if self.owner == Some(source) {
                self.owner = None;
                self.owner_seen = None;
                tracing::debug!(?source, "input owner released");
                true
            } else {
                false
            }
        }
    }

    fn clear(&mut self) {
        self.owner = None;
        self.owner_seen = None;
        // Deliberately keep `last_active`: if a stick was held through a stop, the operator
        // must release it before it can drive again.
    }
}

/// Motion and head are independent: one operator can drive while another adjusts the head.
pub struct InputArbiter {
    motion: Mutex<Domain>,
    head: Mutex<Domain>,
}

impl Default for InputArbiter {
    fn default() -> Self {
        Self::new()
    }
}

impl InputArbiter {
    pub fn new() -> Self {
        Self {
            motion: Mutex::new(Domain::default()),
            head: Mutex::new(Domain::default()),
        }
    }

    /// Whether a velocity frame from `source` should be applied. `active` is false for a
    /// frame that asks for zero motion.
    pub fn motion(&self, source: InputSource, active: bool) -> bool {
        self.motion
            .lock()
            .unwrap()
            .decide(source, active, Instant::now())
    }

    /// The same for a head pose frame.
    pub fn head(&self, source: InputSource, active: bool) -> bool {
        self.head
            .lock()
            .unwrap()
            .decide(source, active, Instant::now())
    }

    /// `robot.stop`, relax, init and gestures: nobody owns an input any more. A held stick
    /// must release before it can move the robot again.
    pub fn clear(&self) {
        self.motion.lock().unwrap().clear();
        self.head.lock().unwrap().clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: InputSource = InputSource(1);
    const B: InputSource = InputSource(2);

    fn at(ms: u64) -> Instant {
        Instant::now() + Duration::from_millis(ms)
    }

    #[test]
    fn an_idle_stranger_cannot_erase_the_owner() {
        let mut d = Domain::default();
        assert!(d.decide(A, true, at(0)));
        assert!(!d.decide(B, false, at(20)));
        assert!(d.decide(A, true, at(40)));
    }

    #[test]
    fn a_new_press_takes_over_but_a_held_stick_does_not() {
        let mut d = Domain::default();
        assert!(d.decide(A, true, at(0)));
        assert!(d.decide(A, true, at(20)));
        // B has been neutral, so this is a new press and pre-empts.
        assert!(d.decide(B, true, at(30)));
        // A was holding; its next frame is not a new press and must be ignored.
        assert!(!d.decide(A, true, at(40)));
    }

    #[test]
    fn a_held_stranger_must_release_before_it_can_drive() {
        let mut d = Domain::default();
        assert!(d.decide(A, true, at(0)));
        assert!(d.decide(A, true, at(20)));
        assert!(d.decide(B, true, at(40))); // B is new, takes over
        assert!(!d.decide(A, true, at(60))); // A is still holding, ignored
        assert!(d.decide(B, false, at(80))); // B releases
        assert!(!d.decide(A, true, at(100))); // A is still holding, not a new press
        assert!(!d.decide(A, false, at(120))); // A releases; nobody owns it, but it is armed
        assert!(d.decide(A, true, at(140))); // now it can drive
    }

    #[test]
    fn only_the_owner_may_release() {
        let mut d = Domain::default();
        assert!(d.decide(A, true, at(0)));
        assert!(!d.decide(B, false, at(20)));
        assert!(d.decide(A, true, at(40)));
        assert!(d.decide(A, false, at(60)));
        assert!(d.decide(A, true, at(80))); // released, so this is a new press
    }

    #[test]
    fn a_silent_owner_times_out_and_frees_the_slot() {
        let mut d = Domain::default();
        assert!(d.decide(A, true, at(0)));
        assert!(d.decide(B, true, at(OWNER_TIMEOUT.as_millis() as u64 + 10)));
    }

    #[test]
    fn a_clear_requires_a_release_for_a_held_source() {
        let mut d = Domain::default();
        assert!(d.decide(A, true, at(0)));
        assert!(d.decide(A, true, at(20)));
        d.clear();
        assert!(!d.decide(A, true, at(40)));
        assert!(!d.decide(A, false, at(60))); // arms A, though it owns nothing
        assert!(d.decide(A, true, at(80)));
    }

    #[test]
    fn motion_and_head_have_independent_owners() {
        let a = InputArbiter::new();
        assert!(a.motion(A, true));
        assert!(a.head(B, true));
        assert!(a.motion(B, true)); // B's first motion press takes over
        assert!(!a.motion(A, true)); // A is still holding, ignored
        assert!(a.head(B, true)); // head ownership is unaffected
    }
}
