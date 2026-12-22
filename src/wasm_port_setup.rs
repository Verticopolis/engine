//! The port's setup commands (#176): calls a host makes on a tower before
//! hour zero ([`crate::setup`]), and the star unlocks and buried treasure a
//! host sets for a tower it offers ([`crate::star_unlocks`],
//! [`crate::buried_treasure`]). They follow `wasm_port.rs`: numbers in,
//! a result record out, a refusal's text in `lastReason()`.
use super::Engine;

impl Engine {
    /// Start the tower with `amount` in funds, before its first step of
    /// play. The record's own value is the balance after; refused (nothing
    /// changed, the balance as it stands) once the clock has run, on a
    /// free-build tower, or outside the catalog's `economy.startBalance`.
    pub(crate) fn port_start_balance(&mut self, amount: f64) -> Vec<f64> {
        self.reason = None;
        let before = self.sim.money;
        match self.sim.start_balance(amount) {
            Ok(()) => self.finish(before, true, None, &[self.sim.money]),
            Err(why) => self.refuse(&why.reason(), &[before]),
        }
    }

    /// Set the tower's star rating before its first step of play. The
    /// record's own value is the rating after; refused (nothing changed, the
    /// rating as it stands) once the clock has run, outside 1 to 5, or below
    /// the tower's own rating.
    pub(crate) fn port_start_star(&mut self, star: f64) -> Vec<f64> {
        self.reason = None;
        let before = self.sim.money;
        let whole = star.is_finite() && star.fract() == 0.0;
        let rating = if whole { star as i64 } else { 0 };
        match self.sim.start_star(rating) {
            Ok(()) => self.finish(before, true, None, &[self.sim.star as f64]),
            Err(why) => self.refuse(&why.reason(), &[self.sim.star as f64]),
        }
    }

    /// Whether the setup window is open: no step of play has run since the
    /// tower was founded or loaded.
    pub(crate) fn port_before_hour_zero(&self) -> bool {
        self.sim.before_hour_zero()
    }

    /// Turns the tower's star unlocks on or off ([`crate::star_unlocks`]), at
    /// any time and in either mode; the record's own value is 1 when they are
    /// on.
    pub(crate) fn port_set_star_unlocks(&mut self, on: bool) -> Vec<f64> {
        self.reason = None;
        let after = self.sim.set_star_unlocks(on);
        self.finish(self.sim.money, true, None, &[f64::from(u8::from(after))])
    }

    /// Turns the tower's buried treasure on or off ([`crate::buried_treasure`]),
    /// at any time and in either mode; the record's own value is 1 when it is
    /// on.
    pub(crate) fn port_set_buried_treasure(&mut self, on: bool) -> Vec<f64> {
        self.reason = None;
        let after = self.sim.set_buried_treasure(on);
        self.finish(self.sim.money, true, None, &[f64::from(u8::from(after))])
    }
}

#[cfg(test)]
#[path = "wasm_port_setup_tests.rs"]
mod tests;
