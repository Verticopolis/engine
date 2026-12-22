//! The tower's buried treasure: whether digging out a basement can turn up a
//! find. On by default, as every tower has always played: the first room
//! built on a basement tile nobody dug before may find $400,000 to $600,000,
//! up to three times a tower (`build.rs`). A host that offers a tower someone
//! set up with goals to meet can turn it off, so the funds the player ends
//! with are the ones they earned.
//!
//! Only the find changes. Basements still cost, build and dig as before, and
//! the tiles dug while it is off still count as dug, so turning it back on
//! never pays for them. With it off the build draws nothing for a find, so
//! the game runs on as if the tower had no treasure left.
//!
//! The switch is part of the tower: a save writes `"buriedTreasure": false`
//! while it is off and nothing while it is on, so every older save loads with
//! it on and a save made with it on keeps its bytes.

use crate::sim::Simulation;

/// The most finds one tower can make.
pub(crate) const MAX_FINDS: f64 = 3.0;

impl Simulation {
    /// Whether digging out a fresh basement tile can turn up buried treasure.
    pub fn buried_treasure(&self) -> bool {
        self.buried_treasure
    }

    /// Turns buried treasure on or off, in either mode and at any time, and
    /// returns the setting after. It changes the finds and nothing else.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let mut sim = Simulation::new_game(1, GameMode::Classic);
    /// assert!(sim.buried_treasure());
    /// assert!(!sim.set_buried_treasure(false));
    /// assert!(!sim.buried_treasure());
    /// ```
    pub fn set_buried_treasure(&mut self, on: bool) -> bool {
        self.buried_treasure = on;
        self.buried_treasure
    }

    /// Whether a fresh basement tile is searched for a find: the treasure is
    /// on and the tower has finds left.
    pub(crate) fn treasure_can_be_found(&self) -> bool {
        self.buried_treasure && self.treasures_found < MAX_FINDS
    }
}

/// The switch a save asks for, as the loader reads it: off only where the
/// save says `"buriedTreasure": false`.
pub(crate) fn loaded_buried_treasure(saved: Option<&serde_json::Value>) -> bool {
    saved != Some(&serde_json::Value::Bool(false))
}

#[cfg(test)]
#[path = "buried_treasure_tests.rs"]
mod tests;
