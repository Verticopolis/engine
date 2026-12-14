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
//! The setup commands are [`Simulation::start_balance`] and
//! [`Simulation::start_star`]. They are neutral: a tower that never calls
//! them plays exactly as before, in either mode, and they carry no
//! randomness, so a replay of the same calls lands on the same tower.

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

/// The highest star rating [`Simulation::start_star`] takes: a tower earns
/// the TOWER rating (6) only by its own evaluation.
pub const START_STAR_MAX: i64 = 5;

/// The first rating whose gate asks for a favorable VIP visit
/// (`cumulative_gates_met`), so a tower set there has had one.
const VIP_GATE_STAR: i64 = 4;

/// Why [`Simulation::start_star`] was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartStarRefusal {
    /// The tower's clock has run since it was founded or loaded.
    ClockRan,
    /// The rating is not from 1 to [`START_STAR_MAX`].
    OutOfRange,
    /// The rating is below the tower's own. A starting rating only raises a
    /// tower: lowering one would leave it with rooms, a VIP visit and
    /// milestones its new rating has not earned.
    BelowCurrent,
}

impl StartStarRefusal {
    /// The refusal in words, for the host to show.
    pub fn reason(self) -> String {
        match self {
            StartStarRefusal::ClockRan => SetupRefusal::ClockRan.reason(),
            StartStarRefusal::OutOfRange => {
                format!("A starting rating is from 1 to {START_STAR_MAX} stars.")
            }
            StartStarRefusal::BelowCurrent => {
                "A starting rating can raise this tower's rating but not lower it.".into()
            }
        }
    }
}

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

    /// Sets the tower's star rating to `star`, from 1 to [`START_STAR_MAX`],
    /// before hour zero, the way a tower saved at that rating opens. From
    /// four stars the tower has had its favorable VIP visit, as a played
    /// tower at that rating has. The milestones the tower now meets are
    /// adopted silently. Refused, changing nothing, once the clock has run,
    /// outside the range, or below the tower's own rating (a starting rating
    /// only raises a tower, so a loaded tower and a TOWER keep theirs). The
    /// rating still only rises by the mode's rules from there.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::facilities::Kind;
    /// use verticopolis_engine::setup::StartStarRefusal;
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let mut sim = Simulation::new_game(1, GameMode::Classic);
    /// assert_eq!(sim.start_star(3), Ok(()));
    /// assert_eq!(sim.star, 3);
    /// assert!(sim.is_unlocked(Kind::HotelSuite));
    /// assert_eq!(sim.start_star(6), Err(StartStarRefusal::OutOfRange));
    /// assert_eq!(sim.start_star(2), Err(StartStarRefusal::BelowCurrent));
    /// ```
    pub fn start_star(&mut self, star: i64) -> Result<(), StartStarRefusal> {
        if self.clock_ran {
            return Err(StartStarRefusal::ClockRan);
        }
        if !(1..=START_STAR_MAX).contains(&star) {
            return Err(StartStarRefusal::OutOfRange);
        }
        if star < self.star {
            return Err(StartStarRefusal::BelowCurrent);
        }
        self.star = star;
        if star >= VIP_GATE_STAR && !self.vip_favorable {
            self.vip_favorable = true;
            self.vip_visits = self.vip_visits.max(1);
        }
        self.adopt_milestones();
        Ok(())
    }
}

#[cfg(test)]
#[path = "setup_tests.rs"]
mod tests;
