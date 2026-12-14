//! A starting balance: the funds a tower opens with, set by a host that
//! offers a custom start or a challenge tower (#176). It is a setup command,
//! not a rule: it works only before hour zero, while the tower's clock has
//! not yet run a step on this engine, and is refused once it has, changing
//! nothing. A tower that never calls it plays exactly as before.
//!
//! The amount must sit within bounds the engine publishes in the catalog
//! (`rules.startingBalance`: [`STARTING_BALANCE_MIN`],
//! [`STARTING_BALANCE_MAX`] and [`STARTING_BALANCE_STEP`]), so a host shows
//! the same limits the engine keeps. It replaces the funds outright: it is
//! not income or a cost, so it adds no ledger line and no log line.
//!
//! Hour zero belongs to the engine's current tower: founding a tower or
//! loading one opens it, and the first step of play closes it for good. The
//! save carries nothing for it. A free-build tower refuses a starting balance,
//! since its funds fill back up after every step ([`crate::creative`]).

use crate::sim::Simulation;

/// The lowest starting balance, in dollars.
pub const STARTING_BALANCE_MIN: f64 = 0.0;

/// The highest starting balance, in dollars.
pub const STARTING_BALANCE_MAX: f64 = 100_000_000.0;

/// A starting balance is a whole number of these, in dollars.
pub const STARTING_BALANCE_STEP: f64 = 1_000.0;

/// Why a starting balance was refused. A refusal changes nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartingBalanceRefusal {
    /// The clock has already run a step of play on this tower.
    ClockStarted,
    /// The tower is a free-build tower, whose funds never run out.
    Creative,
    /// The amount is not a number, or is outside the published bounds.
    OutOfRange,
    /// The amount is not a whole number of [`STARTING_BALANCE_STEP`].
    OffStep,
}

impl StartingBalanceRefusal {
    /// The refusal's stable code: `clockStarted`, `creative`, `outOfRange`
    /// or `offStep`.
    pub fn code(self) -> &'static str {
        match self {
            StartingBalanceRefusal::ClockStarted => "clockStarted",
            StartingBalanceRefusal::Creative => "creative",
            StartingBalanceRefusal::OutOfRange => "outOfRange",
            StartingBalanceRefusal::OffStep => "offStep",
        }
    }

    /// The refusal as a player can read it.
    pub fn reason(self) -> &'static str {
        match self {
            StartingBalanceRefusal::ClockStarted => {
                "The starting balance can only be set before the clock starts."
            }
            StartingBalanceRefusal::Creative => {
                "A free-build tower's funds never run out, so it has no starting balance."
            }
            StartingBalanceRefusal::OutOfRange => {
                "The starting balance must be between $0 and $100,000,000."
            }
            StartingBalanceRefusal::OffStep => {
                "The starting balance must be a whole number of thousands."
            }
        }
    }
}

/// Whether `amount` is a starting balance the engine accepts, ignoring the
/// tower's state: a number within the bounds, on the step.
pub fn check_starting_balance(amount: f64) -> Result<(), StartingBalanceRefusal> {
    if !amount.is_finite() || !(STARTING_BALANCE_MIN..=STARTING_BALANCE_MAX).contains(&amount) {
        return Err(StartingBalanceRefusal::OutOfRange);
    }
    if amount % STARTING_BALANCE_STEP != 0.0 {
        return Err(StartingBalanceRefusal::OffStep);
    }
    Ok(())
}

impl Simulation {
    /// Whether the tower is still before hour zero: no step of play has run
    /// since it was founded or loaded, so a setup command such as
    /// [`Simulation::set_starting_balance`] still takes.
    pub fn before_hour_zero(&self) -> bool {
        !self.clock_run
    }

    /// Sets the tower's funds to `amount`, before hour zero only. Refused,
    /// changing nothing, once the clock has run, on a free-build tower, or
    /// for an amount off the published bounds or step.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::sim::Simulation;
    /// use verticopolis_engine::starting_balance::StartingBalanceRefusal;
    ///
    /// let mut sim = Simulation::new_game(1, GameMode::Classic);
    /// assert_eq!(sim.set_starting_balance(750_000.0), Ok(()));
    /// assert_eq!(sim.money, 750_000.0);
    /// sim.tick(60.0);
    /// assert_eq!(
    ///     sim.set_starting_balance(5_000_000.0),
    ///     Err(StartingBalanceRefusal::ClockStarted)
    /// );
    /// ```
    pub fn set_starting_balance(&mut self, amount: f64) -> Result<(), StartingBalanceRefusal> {
        if self.clock_run {
            return Err(StartingBalanceRefusal::ClockStarted);
        }
        if self.creative {
            return Err(StartingBalanceRefusal::Creative);
        }
        check_starting_balance(amount)?;
        // `+ 0.0` turns a negative zero into zero, so the save writes `0`.
        self.money = amount + 0.0;
        Ok(())
    }
}

#[cfg(test)]
#[path = "starting_balance_tests.rs"]
mod tests;
