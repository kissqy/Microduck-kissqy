//! Metadata for the duckphone's preset actions.
//!
//! The gestures themselves are played by `robotd` since protocol v42 — the daemon owns the head
//! and the mouth. What stays here is what the bridge needs to know without asking the robot: the
//! names it accepts, and the sound beat each one belongs to.

/// The gestures `robot.action` answers to. Anything else is refused before it reaches the wire.
pub const ACTIONS: [&str; 4] = ["look_up", "look_around", "circle", "quack"];

pub fn is_action(name: &str) -> bool {
    ACTIONS.contains(&name)
}

/// The voice-bank tag that goes with a gesture, for the idle director. `None` for a name the
/// page invented, which is then forwarded and left to `robotd` to refuse.
pub fn action_sound(name: &str) -> Option<&'static str> {
    match name {
        "look_up" => Some("coo"),
        "look_around" => Some("inquire"),
        "circle" => Some("greet"),
        "quack" => Some("chirp"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_sound() {
        for name in ACTIONS {
            assert!(action_sound(name).is_some(), "{name}");
            assert!(is_action(name));
        }
    }

    #[test]
    fn an_unknown_action_is_not_accepted() {
        assert!(!is_action("moonwalk"));
        assert!(action_sound("moonwalk").is_none());
    }
}
