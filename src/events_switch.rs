//! The tower's switch for random emergencies (#160). On, the daily roll can
//! start a fire or call in a bomb threat, as it always has. Off, it starts
//! neither, so the player is never asked to choose. The roll is still
//! drawn, and the thief and Santa come as they would; a day whose roll
//! starts no emergency plays exactly as it would with the switch on, and a
//! day whose roll would have goes on to the newspaper draw instead. A fire or a
//! bomb search already under way when the switch goes off runs its course,
//! and a choice already waiting is answered as before.
//!
//! Only a Modern tower can switch them off ([`GameMode::emergencies_toggleable`],
//! the catalog's `rules.emergenciesToggleable`); a Classic tower always has
//! them, as in 1994. The switch is part of the tower: a save writes
//! `"emergencies": false` while it is off and nothing while it is on, so
//! every older save loads with emergencies on.

use crate::clock::GameMode;
use crate::facilities::Kind;
use crate::sim::Simulation;

impl Simulation {
    /// Whether the daily roll can start a fire or call in a bomb threat.
    /// Always true in Classic.
    pub fn emergencies(&self) -> bool {
        self.emergencies
    }

    /// Turns random fires and bomb threats on or off, and returns the
    /// setting after. Only a Modern tower can turn them off; a Classic tower
    /// keeps them and this returns `true`.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let mut modern = Simulation::new_game(1, GameMode::Modern);
    /// assert!(modern.emergencies());
    /// assert!(!modern.set_emergencies(false));
    ///
    /// let mut classic = Simulation::new_game(1, GameMode::Classic);
    /// assert!(classic.set_emergencies(false));
    /// ```
    pub fn set_emergencies(&mut self, on: bool) -> bool {
        if self.mode.emergencies_toggleable() {
            self.emergencies = on;
        }
        self.emergencies
    }

    /// Whether today's fire roll may start a fire: the switch is on and, in
    /// Classic, the tower has Security. The Security scan runs last, so it
    /// costs nothing on the days no fire rolls.
    pub(super) fn fire_may_break_out(&self) -> bool {
        self.emergencies && (!self.mode.fire_needs_security() || self.has_any(Kind::Security))
    }

    /// Whether today's roll may call in a bomb threat: the switch is on, no
    /// search is under way and, in Classic, the tower has Security.
    pub(super) fn ransom_may_be_called(&self) -> bool {
        self.emergencies
            && self.events.bomb.is_none()
            && (!self.mode.ransom_needs_security() || self.has_any(Kind::Security))
    }
}

/// The switch a save asks for, as the loader reads it: off only where the
/// mode allows it and the save says `"emergencies": false`.
pub(crate) fn loaded_emergencies(mode: GameMode, saved: Option<&serde_json::Value>) -> bool {
    !(mode.emergencies_toggleable() && saved == Some(&serde_json::Value::Bool(false)))
}

#[cfg(test)]
#[path = "events_switch_tests.rs"]
mod tests;
