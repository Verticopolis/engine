//! Setup before hour zero (#176): what a host may set on a tower before its
//! clock first runs, and nothing after.
//!
//! A host that offers a challenge tower (a starting budget, a tower, goals
//! and a deadline) sets the tower up once it is founded or loaded and before
//! the first step of play. The window opens each time a tower is founded or
//! loaded and closes at the first step of play ([`Simulation::advance_step`]);
//! a `tick` that runs no step leaves it open. Once it closes, every setup
//! command is refused and changes nothing. The window is not saved: a tower
//! loaded again opens a new one, as a fresh copy of that tower would.
//!
//! The one setup command so far is [`Simulation::start_balance`]. It is
//! neutral: a tower that never calls it plays exactly as before, in either
//! mode, and it carries no randomness, so a replay of the same calls lands
//! on the same tower.

use crate::services::with_thousands;
use crate::sim::Simulation;

/// The smallest starting balance [`Simulation::start_balance`] takes.
pub const START_BALANCE_MIN: f64 = 0.0;

/// The largest starting balance [`Simulation::start_balance`] takes: fifty
/// times a new tower's treasury.
pub const START_BALANCE_MAX: f64 = 100_000_000.0;

/// The step a starting balance moves in: every balance
/// [`Simulation::start_balance`] takes is a multiple of it, so a setup
/// screen's field steps the same way.
pub const START_BALANCE_STEP: f64 = 1_000.0;

/// Why a setup command was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupRefusal {
    /// The tower's clock has run since it was founded or loaded.
    ClockRan,
    /// The tower is a free-build tower, whose funds fill back up after every
    /// step, so a balance set now would not hold.
    Creative,
    /// The amount is not a multiple of [`START_BALANCE_STEP`] from
    /// [`START_BALANCE_MIN`] to [`START_BALANCE_MAX`].
    OutOfRange,
}

impl SetupRefusal {
    /// The refusal in words, for the host to show.
    pub fn reason(self) -> String {
        match self {
            SetupRefusal::ClockRan => {
                "The clock has run since this tower was opened. A tower is set up before its first step of play.".into()
            }
            SetupRefusal::Creative => {
                "Free building keeps the funds full. Turn it off before setting a balance.".into()
            }
            SetupRefusal::OutOfRange => format!(
                "A starting balance is a multiple of ${} from ${} to ${}.",
                with_thousands(START_BALANCE_STEP),
                with_thousands(START_BALANCE_MIN),
                with_thousands(START_BALANCE_MAX)
            ),
        }
    }
}

impl Simulation {
    /// Whether the setup window is open: no step of play has run since the
    /// tower was founded or loaded.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let mut sim = Simulation::new_game(1, GameMode::Classic);
    /// assert!(sim.before_hour_zero());
    /// sim.tick(0.0);
    /// assert!(sim.before_hour_zero(), "a tick that runs no step leaves it open");
    /// sim.tick(1.0);
    /// assert!(!sim.before_hour_zero());
    /// ```
    pub fn before_hour_zero(&self) -> bool {
        !self.clock_ran
    }

    /// Sets the tower's money to `amount` before hour zero: a multiple of
    /// [`START_BALANCE_STEP`] from [`START_BALANCE_MIN`] to
    /// [`START_BALANCE_MAX`] (the catalog's `economy.startBalance`). Refused, changing nothing, once the
    /// clock has run, on a free-build tower, or outside those bounds. It is
    /// a balance, not income: the ledger and the quarter's books are left as
    /// they are. It may be called again while the window is open; the last
    /// call stands.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::setup::SetupRefusal;
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let mut sim = Simulation::new_game(1, GameMode::Modern);
    /// assert_eq!(sim.start_balance(750_000.0), Ok(()));
    /// assert_eq!(sim.money, 750_000.0);
    /// sim.tick(60.0);
    /// assert_eq!(sim.start_balance(1_000.0), Err(SetupRefusal::ClockRan));
    /// ```
    pub fn start_balance(&mut self, amount: f64) -> Result<(), SetupRefusal> {
        if self.clock_ran {
            return Err(SetupRefusal::ClockRan);
        }
        if self.creative {
            return Err(SetupRefusal::Creative);
        }
        // Every amount in range is exact in an f64, so the step test is too.
        let stepped = amount.is_finite() && (amount / START_BALANCE_STEP).fract() == 0.0;
        if !stepped || !(START_BALANCE_MIN..=START_BALANCE_MAX).contains(&amount) {
            return Err(SetupRefusal::OutOfRange);
        }
        // `+ 0.0` turns a -0 into 0, so the save writes the same bytes.
        self.money = amount + 0.0;
        Ok(())
    }
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
