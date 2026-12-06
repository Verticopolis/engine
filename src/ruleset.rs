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
//! 5. On a step that starts a new day (at midnight): [`Ruleset::before_day`],
//!    the daily work (its rent, its emergencies roll and the rest), then
//!    [`Ruleset::after_day`].
//!
//! Each hook runs once per phase, never once per person or room, and gets
//! the whole simulation. The two moves hooks run on every step, which is up
//! to four times a rendered frame in the web game, so they are a per-step
//! cost; the hour and day hooks run once an hour and once a day. A moves
//! hook that issues a command every step makes the engine rebuild what it
//! keys on the tower's revision every step, so keep commands to the hour and
//! day hooks unless a rule needs them sooner.
//!
//! # What a hook may do
//!
//! A hook reads the simulation's public fields and changes the game through
//! its commands and the tower's (`Tower::set_stop`, a build, a demolition),
//! the way a host does between steps. Writing a room's or a person's fields
//! directly skips the marks and the `tower.revision` bump the commands make,
//! so a [`crate::view::ViewReader`]'s frames and every revision-keyed index
//! go stale. Two exceptions, both the way the engine's own rules do it: a
//! hook that charges or pays the player changes `money` and records the same
//! amount with [`Simulation::record_money`] under the ledger category it
//! belongs to, so the books still add up; and a hook posts a line in the
//! tower's log with [`Simulation::emit`].
//!
//! A hook never calls [`Simulation::tick`] or `advance_step`, and never moves
//! the clock: a nested step runs the hour's and the day's work, and the
//! outer step then runs them again. A ruleset that needs randomness keeps
//! its own generator (a [`crate::rng::Rng`] it seeds and saves); drawing
//! from `sim.rng` moves the engine's own stream, and the game stops being
//! the one its seed and commands describe.
//!
//! # Its slot while it runs
//!
//! While a hook runs, the ruleset is out of its slot:
//! [`Simulation::ruleset_mut`] answers `None` inside it, and the ruleset goes
//! back in when the hook returns. A hook therefore cannot remove its own
//! ruleset: [`Simulation::set_ruleset`] with `None` from inside a hook does
//! nothing, and the running ruleset goes back in. A hook that installs
//! another ruleset drops the running one, with its state, when it returns;
//! the new one starts with the next call, which may be an `after_*` hook
//! whose `before_*` it never got. A host removes or replaces a ruleset
//! between steps.
//!
//! ```
//! use verticopolis_engine::clock::GameMode;
//! use verticopolis_engine::ruleset::Ruleset;
//! use verticopolis_engine::sim::Simulation;
//!
//! /// A toy rule: the tower is paid a dollar at the start of each day.
//! struct Allowance;
//!
//! impl Ruleset for Allowance {
//!     fn after_day(&mut self, sim: &mut Simulation) {
//!         sim.money += 1.0;
//!         sim.record_money("offices", 1.0);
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
    ///
    /// Call it between steps. Inside a hook the running ruleset is out of
    /// its slot, so this returns `None`, `None` removes nothing, and a
    /// ruleset installed there replaces the running one when the hook
    /// returns (see the [module](self), "Its slot while it runs").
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
