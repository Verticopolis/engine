//! The tower's star unlocks: whether a kind waits for its star rating
//! (`min_star`) before it may be built, and whether the Sky Bridge waits for
//! its star bar. On by default, as every tower has always played. A host that
//! offers a tower someone else set up (a challenge whose author chose every
//! room the player may build) can turn them off, so every kind the mode
//! offers may be built from the start while the funds stay real.
//!
//! Only what may be built changes. The tower still earns, pays, rates and
//! grows by the mode's rules, and the stars still count for everything else:
//! the duties a rating asks for, the visits it brings, the ransom calls. A
//! free-build tower ([`crate::creative`]) unlocks every kind either way.
//!
//! The switch is part of the tower: a save writes `"starUnlocks": false` while
//! they are off and nothing while they are on, so every older save loads
//! with them on and a save made with them on keeps its bytes.

use crate::sim::Simulation;

impl Simulation {
    /// Whether a kind waits for its star rating before it may be built, and
    /// the Sky Bridge for its star bar.
    pub fn star_unlocks(&self) -> bool {
        self.star_unlocks
    }

    /// Turns the star unlocks on or off, in either mode, and returns the
    /// setting after. It changes what may be built and nothing else.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::facilities::Kind;
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let mut sim = Simulation::new_game(1, GameMode::Classic);
    /// assert!(!sim.is_unlocked(Kind::HotelSingle));
    /// assert!(!sim.set_star_unlocks(false));
    /// assert!(sim.is_unlocked(Kind::HotelSingle));
    /// assert_eq!(sim.money, verticopolis_engine::sim::STARTING_MONEY, "the funds stay real");
    /// ```
    pub fn set_star_unlocks(&mut self, on: bool) -> bool {
        self.star_unlocks = on;
        self.star_unlocks
    }

    /// Whether the star rating stands between the tower and what it builds:
    /// the star unlocks are on and the tower is not a free-build one.
    pub(crate) fn unlocks_by_star(&self) -> bool {
        self.star_unlocks && !self.creative
    }
}

/// The switch a save asks for, as the loader reads it: off only where the
/// save says `"starUnlocks": false`.
pub(crate) fn loaded_star_unlocks(saved: Option<&serde_json::Value>) -> bool {
    saved != Some(&serde_json::Value::Bool(false))
}

#[cfg(test)]
#[path = "star_unlocks_tests.rs"]
mod tests;
