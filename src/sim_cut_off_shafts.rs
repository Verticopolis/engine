//! The notice for a passenger elevator that nothing connects to the lobby
//! (web#2752). Riders start from the ground lobby, so such a shaft carries no
//! one, and the rooms it was built for stay empty. The stranded floor notice
//! (`services.rs`) covers a floor the transport reaches with too long a climb;
//! this one covers a shaft the transport never reaches at all.
//!
//! Each cut-off shaft is named once, at the day's end, and again only after
//! it has been connected (or taken out and built again). The shafts already
//! named ride in the save's `nudged` list (`sim_nudges_save.rs`), so a
//! reloaded tower does not name a shaft the game that saved had named.

use crate::sim::{LogKind, Simulation};

impl Simulation {
    /// The passenger elevators none of whose stops the ground lobby's
    /// transport reaches, as (id, bottom floor, top floor), in build order.
    pub(crate) fn cut_off_shafts(&self) -> Vec<(i64, i64, i64)> {
        self.tower
            .transports
            .iter()
            .filter(|t| t.kind.is_elevator() && !t.kind.is_staff_only_transport())
            .filter(|t| {
                !t.stop_floors()
                    .iter()
                    .any(|&f| self.tower.is_floor_served(f))
            })
            .map(|t| (t.id, t.bottom, t.top))
            .collect()
    }

    /// Names each shaft newly cut off from the lobby, once, and forgets the
    /// shafts that are connected again or gone.
    pub fn nudge_cut_off_shafts(&mut self) {
        let cut = self.cut_off_shafts();
        self.cut_off_shafts_nudged
            .retain(|id| cut.iter().any(|&(c, ..)| c == *id));
        for (id, bottom, top) in cut {
            if self.cut_off_shafts_nudged.insert(id) {
                let notice = cut_off_notice(bottom, top, self.mode.advises_fixes());
                self.emit(&notice, LogKind::Info);
            }
        }
    }
}

/// "floors 3 to 6", "B2 to floor 4", "B3 to B1".
fn span(bottom: i64, top: i64) -> String {
    let label = |f: i64| {
        if f >= 1 {
            format!("floor {f}")
        } else {
            format!("B{}", 1 - f)
        }
    };
    if bottom >= 1 {
        format!("floors {bottom} to {top}")
    } else {
        format!("{} to {}", label(bottom), label(top))
    }
}

/// The notice. Classic names the cause only, as the 1994 game's messages did
/// (#549); Modern adds the fix.
pub(crate) fn cut_off_notice(bottom: i64, top: i64, advises_fixes: bool) -> String {
    let cause = format!(
        "The elevator on {} doesn't connect to the lobby, so no one can ride it.",
        span(bottom, top)
    );
    if advises_fixes {
        format!(
            "{cause} Run it down to a lobby, or link it to one with stairs or another elevator."
        )
    } else {
        cause
    }
}
