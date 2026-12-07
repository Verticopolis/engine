//! The ransom call (manual p.62): a caller demands $300,000 or a bomb goes
//! off. The daily roll calls one in at four stars and up; a host that picks
//! the day itself (a scenario, a tutorial) calls one in with
//! [`Simulation::call_in_ransom`]. Either way the player answers it with
//! [`Simulation::resolve_choice`]: pay, or let Security search for the bomb.

use crate::facilities::Kind;
use crate::sim::{LogKind, Simulation};
use crate::star::BOMB_THREATS_FROM_STAR;

use super::PendingChoice;

/// What the caller demands, in dollars.
pub const RANSOM: f64 = 300_000.0;

/// Why [`Simulation::call_in_ransom`] refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RansomRefusal {
    /// An emergency choice is already waiting for the player's answer.
    Pending,
    /// The tower has fewer stars than the daily roll's ransom calls need
    /// ([`BOMB_THREATS_FROM_STAR`]).
    Stars,
    /// The tower's emergencies are off ([`Simulation::set_emergencies`]).
    Off,
    /// Security is already searching for a bomb.
    Searching,
    /// The mode calls in a ransom only on a tower with Security (Classic),
    /// and this one has none.
    Security,
}

impl RansomRefusal {
    /// The port's `reason` string.
    pub fn reason(&self) -> &'static str {
        match self {
            RansomRefusal::Pending => "pending",
            RansomRefusal::Stars => "stars",
            RansomRefusal::Off => "off",
            RansomRefusal::Searching => "searching",
            RansomRefusal::Security => "security",
        }
    }
}

impl Simulation {
    /// Calls in the ransom the daily roll calls in, on the day the host
    /// picks: the same [pending choice](super::EventSystem::pending), price
    /// and log line, refused where the roll would call none in. Returns the
    /// ransom. It takes no money and draws nothing from the random stream.
    /// Like the roll's, a call still unanswered when the next day starts is
    /// declined, so one called in late in the day leaves little time to pay.
    pub fn call_in_ransom(&mut self) -> Result<f64, RansomRefusal> {
        if self.events.pending.is_some() {
            return Err(RansomRefusal::Pending);
        }
        if self.star < BOMB_THREATS_FROM_STAR {
            return Err(RansomRefusal::Stars);
        }
        if let Some(why) = self.ransom_bar() {
            return Err(why);
        }
        self.put_ransom_call();
        Ok(RANSOM)
    }

    /// What keeps a ransom call away on a tower with the stars for one:
    /// the switch off, a search under way or, in Classic, no Security. The
    /// Security scan runs last, so it costs nothing on the days the roll
    /// calls none in.
    pub(super) fn ransom_bar(&self) -> Option<RansomRefusal> {
        if !self.emergencies {
            Some(RansomRefusal::Off)
        } else if self.events.bomb.is_some() {
            Some(RansomRefusal::Searching)
        } else if self.mode.ransom_needs_security() && !self.has_any(Kind::Security) {
            Some(RansomRefusal::Security)
        } else {
            None
        }
    }

    /// Puts the ransom call up for the player's answer and logs it.
    pub(super) fn put_ransom_call(&mut self) {
        let message = "💣 A caller demands a $300,000 ransom or a bomb detonates. Pay, or have Security search the tower.".to_string();
        self.events.pending = Some(PendingChoice {
            kind: "bombThreat",
            cost: RANSOM,
            message: message.clone(),
        });
        self.emit(&message, LogKind::Bad);
    }
}

#[cfg(test)]
#[path = "events_ransom_tests.rs"]
mod tests;
