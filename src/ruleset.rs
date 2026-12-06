//! Extension points for rulesets: rules a crate built on this one adds to a
//! game, run at fixed points of each step.
//!
//! The engine installs no ruleset of its own. With none installed, a step
//! runs exactly as it always has: nothing below draws a random number, saves
//! a key or changes the conformance lock. A host that installs one takes on
//! keeping its own state, its own randomness and its own save; the engine
//! neither saves a ruleset nor restores one, and a tower swap
//! ([`crate::sim::Simulation`] built anew) starts without one.
//!
//! # The phase order
//!
//! Each step calls an installed ruleset in this order, and a release that
//! changes it says so in its notes:
//!
//! 1. The clock advances by the step.
//! 2. [`Ruleset::before_moves`], the crowd and the cars move, then
//!    [`Ruleset::after_moves`]. A step that moves nobody (a bomb search's
//!    lockdown) skips all three.
//! 3. Construction finishes and a running search or fire response advances.
//! 4. On a step that starts a new hour: [`Ruleset::before_hour`], the hourly
//!    work, then [`Ruleset::after_hour`].
//! 5. On a step that starts a new day: [`Ruleset::before_day`], the daily
//!    work (its rent, its emergencies roll and the rest), then
//!    [`Ruleset::after_day`].
//!
//! Each hook runs once per phase, never once per person or room, and gets
//! the whole simulation. While a hook runs, the ruleset is out of its slot:
//! [`Simulation::ruleset_mut`] answers `None` inside it, and the ruleset goes
//! back in when the hook returns, unless the hook installed another.
//!
//! ```
//! use verticopolis_engine::clock::GameMode;
//! use verticopolis_engine::ruleset::Ruleset;
//! use verticopolis_engine::sim::Simulation;
//!
//! /// A toy rule: the tower is paid a dollar each morning.
//! struct Allowance;
//!
//! impl Ruleset for Allowance {
//!     fn after_day(&mut self, sim: &mut Simulation) {
//!         sim.money += 1.0;
//!     }
//! }
//!
//! let mut plain = Simulation::new_game(1, GameMode::Modern);
//! let mut paid = Simulation::new_game(1, GameMode::Modern);
//! paid.set_ruleset(Some(Box::new(Allowance)));
//! plain.tick(3.0 * 24.0 * 60.0);
//! paid.tick(3.0 * 24.0 * 60.0);
//! assert_eq!(paid.money - plain.money, 3.0);
//! ```

use crate::sim::Simulation;

/// Rules a crate adds on top of the engine's own. Every hook does nothing
/// unless the ruleset overrides it; see the [module](self) for when each
/// runs.
pub trait Ruleset: Send {
    /// Before the crowd and the cars move, with the step's length.
    fn before_moves(&mut self, _sim: &mut Simulation, _dt_minutes: f64) {}

    /// After the crowd and the cars moved, with the step's length.
    fn after_moves(&mut self, _sim: &mut Simulation, _dt_minutes: f64) {}

    /// At the top of an hour, before the engine's hourly work.
    fn before_hour(&mut self, _sim: &mut Simulation) {}

    /// At the top of an hour, after the engine's hourly work.
    fn after_hour(&mut self, _sim: &mut Simulation) {}

    /// At the start of a day, before the engine's daily work.
    fn before_day(&mut self, _sim: &mut Simulation) {}

    /// At the start of a day, after the engine's daily work.
    fn after_day(&mut self, _sim: &mut Simulation) {}

    /// The ruleset as its own type, for the crate that installed it to read
    /// its state back through [`Simulation::ruleset_mut`]: an implementation
    /// returns `Some(self)`. The default, `None`, keeps it opaque.
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        None
    }
}

impl Simulation {
    /// Installs a ruleset (or, with `None`, removes the one installed) and
    /// returns the one it replaces. The engine never installs one itself.
    pub fn set_ruleset(&mut self, ruleset: Option<Box<dyn Ruleset>>) -> Option<Box<dyn Ruleset>> {
        std::mem::replace(&mut self.ruleset, ruleset)
    }

    /// The installed ruleset, if any. `None` inside a hook, while the
    /// running ruleset is out of its slot.
    pub fn ruleset_mut(&mut self) -> Option<&mut (dyn Ruleset + 'static)> {
        self.ruleset.as_deref_mut()
    }

    /// Runs `hook` on the installed ruleset with the simulation, if one is
    /// installed. A hook that installs another ruleset keeps it; otherwise
    /// the running one goes back in its slot.
    pub(crate) fn with_ruleset(&mut self, hook: impl FnOnce(&mut dyn Ruleset, &mut Simulation)) {
        let Some(mut running) = self.ruleset.take() else {
            return;
        };
        hook(running.as_mut(), self);
        if self.ruleset.is_none() {
            self.ruleset = Some(running);
        }
    }
}

#[cfg(test)]
#[path = "ruleset_tests.rs"]
mod tests;
