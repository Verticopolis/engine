//! The port's emergency commands: the calls that put an offer up for the
//! player's answer, which `answerChoice` gives. They follow `wasm_port.rs`:
//! numbers in, a result record out, a refusal's text in `lastReason()`.
use super::Engine;

impl Engine {
    /// Put the fire-rescue offer up again while a fire burns (Options > Call
    /// Fire Rescue), with its price. "none" with no fire, "pending" while a
    /// choice already waits; both carry 0. The offer itself charges nothing.
    pub(crate) fn port_call_fire_rescue(&mut self) -> Vec<f64> {
        self.reason = None;
        let before = self.sim.money;
        match self.sim.call_fire_rescue() {
            Ok(cost) => self.finish(before, true, None, &[cost]),
            Err(why) => self.refuse(why.reason(), &[0.0]),
        }
    }

    /// Call in the ransom the daily roll calls in, with the ransom. Refused
    /// with "pending", "stars", "off", "searching" or "security" (see
    /// `RansomRefusal`), each carrying 0. The call itself charges nothing.
    pub(crate) fn port_call_in_ransom(&mut self) -> Vec<f64> {
        self.reason = None;
        let before = self.sim.money;
        match self.sim.call_in_ransom() {
            Ok(cost) => self.finish(before, true, None, &[cost]),
            Err(why) => self.refuse(why.reason(), &[0.0]),
        }
    }
}
