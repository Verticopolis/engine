//! The news of a waiting line jammed past an hour. Riders who have waited an
//! hour for one elevator at one floor make a Bulletin line naming the floor
//! and the shaft, so the player sees where transit is jammed. Modern only,
//! since Classic riders give up within the hour.
//!
//! Each line (shaft, floor) is named once when its jam starts, and again only
//! after it has cleared: an hourly pass that finds no one in it waiting past
//! the hour forgets it. (It used to be named again every game hour while
//! new riders kept crossing the hour.)
//! The lines already named ride in the save's `nudged` list
//! (`sim_nudges_save.rs`) as `longLine:<shaft>:<floor>`, so a reloaded tower
//! names a line only when the game that saved would have. This is news only:
//! nothing here changes a rider, a car or a number the game keeps.

use crate::crowd::{PState, GIVE_UP};
use crate::sim::{LogKind, Simulation};

impl Simulation {
    /// The lines with someone in them waiting past the hour, as (shaft,
    /// floor) with that line's longest wait, read from the people themselves.
    fn jammed_lines(&self) -> std::collections::BTreeMap<(i64, i64), f64> {
        let mut lines = std::collections::BTreeMap::new();
        let waiting = (self.crowd.people.iter()).filter(|p| p.state == PState::Waiting);
        for p in waiting.filter(|p| p.wait >= GIVE_UP) {
            let Some(shaft) = p.shaft_id else { continue };
            let worst = lines.entry((shaft, p.floor)).or_insert(p.wait);
            *worst = worst.max(p.wait);
        }
        lines
    }

    /// Forgets the lines that have cleared, then names the line with the
    /// longest wait among those not yet named, once. One line an hour at
    /// most, as before.
    pub(crate) fn warn_long_lines(&mut self) {
        if !self.tower.mode.routes_by_expected_time() {
            return;
        }
        let jammed = self.jammed_lines();
        self.long_lines_nudged
            .retain(|line| jammed.contains_key(line));
        let transports = &self.tower.transports;
        let fresh = (jammed.iter())
            .filter(|(line, _)| !self.long_lines_nudged.contains(line))
            .filter_map(|(&line, &wait)| {
                let t = transports.iter().find(|t| t.id == line.0)?;
                Some((line, wait, t.kind.facility().name))
            });
        let worst = fresh.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        let Some(((shaft, floor), _, name)) = worst else {
            return;
        };
        let msg = format!(
            "Riders on {} have waited over an hour for the {name} there. Add cars, or another way up, to clear the line.",
            self.floor_label(floor),
        );
        self.long_lines_nudged.insert((shaft, floor));
        self.emit(&msg, LogKind::Bad);
    }
}
