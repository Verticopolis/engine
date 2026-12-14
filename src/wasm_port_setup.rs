//! The port's setup commands (#176): calls a host makes on a tower before
//! hour zero ([`crate::setup`]). They follow `wasm_port.rs`: numbers in, a
//! result record out, a refusal's text in `lastReason()`.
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

    /// Whether the setup window is open: no step of play has run since the
    /// tower was founded or loaded.
    pub(crate) fn port_before_hour_zero(&self) -> bool {
        self.sim.before_hour_zero()
    }
}

#[cfg(test)]
#[path = "wasm_port_setup_tests.rs"]
mod tests;
