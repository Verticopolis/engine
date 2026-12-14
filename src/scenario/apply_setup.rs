//! The scenario commands that set a tower up for a host: the setup commands
//! before hour zero (`crate::setup`) and the star gates (`crate::star_gates`).

use super::expect::{expect_ok, expect_outcome};
use super::Command;
use crate::sim::Simulation;

/// Runs `c` when it is a setup command, with its outcome; `None` for any
/// other command.
pub(super) fn apply_setup(sim: &mut Simulation, c: &Command) -> Option<Result<(), String>> {
    Some(match c {
        Command::StartBalance {
            amount,
            expect_fail,
            reason,
        } => {
            let r = sim.start_balance(*amount);
            let got = r.err().map(crate::setup::SetupRefusal::reason);
            expect_outcome(
                r.is_ok(),
                got.as_deref(),
                expect_fail,
                reason,
                "startBalance",
            )
        }
        Command::StartStar {
            star,
            expect_fail,
            reason,
        } => {
            let r = sim.start_star(*star);
            let got = r.err().map(crate::setup::StartStarRefusal::reason);
            expect_outcome(r.is_ok(), got.as_deref(), expect_fail, reason, "startStar")
        }
        Command::SetStarGates { on } => expect_ok(
            sim.set_star_gates(*on) == *on,
            false,
            "setStarGates",
            Some("the star gates did not change"),
        ),
        _ => return None,
    })
}
