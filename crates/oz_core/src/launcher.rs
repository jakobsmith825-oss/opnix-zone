//! What a game needs to know about the launcher that may have started it.
//!
//! `opnix_zone` starts each game as a process of its own. All a game does with that is call
//! its way out by the right name.

/// Set in a game's environment when it was picked in the launcher.
pub const LAUNCHED: &str = "OPNIX_ZONE_LAUNCHED";

/// The last entry of a game's main menu: where leaving the game leads.
pub fn quit_label() -> &'static str {
    label(std::env::var_os(LAUNCHED).is_some())
}

fn label(launched: bool) -> &'static str {
    if launched { "BACK TO ALL GAMES" } else { "QUIT" }
}

#[cfg(test)]
mod tests {
    #[test]
    fn leaving_is_called_what_it_does() {
        assert_eq!(super::label(false), "QUIT");
        assert_ne!(super::label(true), "QUIT");
    }
}
