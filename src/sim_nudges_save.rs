//! The once-only notices a tower has already shown (`nudged`). Each service
//! shortfall notice (waste, suite parking, office parking), the stranded
//! floor notice and the cut-off metro platform notice shows once when its
//! problem starts and again only after the problem has cleared. The flags
//! that remember it ride in the save, so a reloaded tower does not show a
//! notice the game that saved had already shown, and plays on as that game
//! would (engine#183).
//!
//! Each passenger elevator already named as cut off from the lobby
//! (`sim_cut_off_shafts.rs`) rides in the same list as `cutOffShaft:<id>`,
//! and each waiting line already named as past an hour
//! (`sim_long_lines.rs`) as `longLine:<shaft>:<floor>`.
//!
//! The save writes the names of the flags that are set, and leaves the key
//! out when none is, as every save did before. A save without the key, or
//! with a value of another shape, loads with every flag clear; a name it does
//! not know is skipped.

use serde_json::Value;

use crate::sim::Simulation;

/// The save key.
pub(crate) const NUDGED_KEY: &str = "nudged";

/// Each flag's name in the save.
const WASTE: &str = "waste";
const SUITE_PARKING: &str = "suiteParking";
const OFFICE_PARKING: &str = "officeParking";
const STRANDED: &str = "stranded";
const METRO_PLATFORM: &str = "metroPlatform";
/// A cut-off shaft's name in the save is this and the shaft's id.
const CUT_OFF_SHAFT: &str = "cutOffShaft:";
/// A long line's name in the save is this, its shaft's id and its floor.
const LONG_LINE: &str = "longLine:";

impl Simulation {
    /// The names of the flags that are set, or `None` when none is.
    pub(crate) fn nudged_json(&self) -> Option<Value> {
        let mut names: Vec<Value> = [
            (self.waste_nudged, WASTE),
            (self.suite_parking_nudged, SUITE_PARKING),
            (self.office_parking_nudged, OFFICE_PARKING),
            (self.stranded_nudged, STRANDED),
            (self.metro_platform_nudged, METRO_PLATFORM),
        ]
        .into_iter()
        .filter(|(set, _)| *set)
        .map(|(_, name)| Value::from(name))
        .collect();
        names.extend(
            self.cut_off_shafts_nudged
                .iter()
                .map(|id| Value::from(format!("{CUT_OFF_SHAFT}{id}"))),
        );
        names.extend(
            self.long_lines_nudged
                .iter()
                .map(|(shaft, floor)| Value::from(format!("{LONG_LINE}{shaft}:{floor}"))),
        );
        (!names.is_empty()).then(|| Value::Array(names))
    }

    /// Sets the flags a save's `nudged` list names.
    pub(crate) fn restore_nudged(&mut self, v: &Value) {
        let Some(names) = v.as_array() else {
            return;
        };
        for name in names.iter().filter_map(Value::as_str) {
            match name {
                WASTE => self.waste_nudged = true,
                SUITE_PARKING => self.suite_parking_nudged = true,
                OFFICE_PARKING => self.office_parking_nudged = true,
                STRANDED => self.stranded_nudged = true,
                METRO_PLATFORM => self.metro_platform_nudged = true,
                _ => {
                    if let Some(id) = name
                        .strip_prefix(CUT_OFF_SHAFT)
                        .and_then(|id| id.parse::<i64>().ok())
                    {
                        self.cut_off_shafts_nudged.insert(id);
                    } else if let Some(line) = name.strip_prefix(LONG_LINE).and_then(long_line) {
                        self.long_lines_nudged.insert(line);
                    }
                }
            }
        }
    }
}

/// A long line's (shaft, floor) from the rest of its saved name.
fn long_line(rest: &str) -> Option<(i64, i64)> {
    let (shaft, floor) = rest.split_once(':')?;
    Some((shaft.parse().ok()?, floor.parse().ok()?))
}
