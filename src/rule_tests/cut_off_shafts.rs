//! A passenger elevator nothing connects to the lobby gets one Bulletin line
//! of its own (web#2752): riders start from the ground lobby, so it carries
//! no one and its floors stay empty.
use crate::clock::GameMode;
use crate::facilities::Kind;
use crate::load::deserialize;
use crate::sim::Simulation;
use crate::sim_cut_off_shafts::cut_off_notice;
use crate::tower::UnitState;
use serde_json::json;

use super::{lay_row, put, seat, MID};

const NOTICE: &str = "doesn't connect to the lobby";

fn count(sim: &Simulation) -> usize {
    sim.log.iter().filter(|e| e.text.contains(NOTICE)).count()
}

/// A lobby, floors 2 to 8, an occupied condo on floor 4 and an elevator on
/// floors 3 to 6 that never comes down to the lobby. Answers the shaft's id.
fn cut_off(mode: GameMode) -> (Simulation, i64) {
    let mut sim = Simulation::new_game(3, mode);
    sim.money = 1e12;
    lay_row(&mut sim, Kind::Lobby, 1);
    for floor in 2..=8 {
        lay_row(&mut sim, Kind::Floor, floor);
    }
    let condo = put(&mut sim, Kind::Condo, 4, MID + 30);
    seat(&mut sim, condo, UnitState::Occupied, 1.0);
    let id = sim
        .tower
        .place_transport(Kind::ElevatorStandard, MID, 3, 6)
        .unit_id
        .expect("the shaft");
    (sim, id)
}

#[test]
fn a_shaft_cut_off_from_the_lobby_is_named_once_at_the_days_end() {
    let (mut sim, id) = cut_off(GameMode::Classic);
    assert!(!sim.tower.is_floor_served(4), "nothing reaches floor 4");
    assert!(
        sim.stranded_floors(true).is_empty(),
        "the stranded notice skips it"
    );
    let day = sim.clock.day();
    while sim.clock.day() == day {
        sim.tick(1.0);
    }
    assert_eq!(count(&sim), 1, "the day's end names it");
    let notice = sim
        .log
        .iter()
        .rev()
        .find(|e| e.text.contains(NOTICE))
        .unwrap();
    assert_eq!(notice.text, cut_off_notice(3, 6, false));
    assert_eq!(
        notice.text,
        "The elevator on floors 3 to 6 doesn't connect to the lobby, so no one can ride it."
    );
    sim.nudge_cut_off_shafts();
    assert_eq!(count(&sim), 1, "once, not every day");
    assert!(sim.cut_off_shafts_nudged.contains(&id));
}

#[test]
fn the_notice_names_the_fix_in_modern_only() {
    let (mut sim, _) = cut_off(GameMode::Modern);
    sim.nudge_cut_off_shafts();
    let notice = &sim.log.last().unwrap().text;
    assert_eq!(notice, &cut_off_notice(3, 6, true));
    assert!(notice
        .ends_with("Run it down to a lobby, or link it to one with stairs or another elevator."));
    assert!(cut_off_notice(-2, 0, false).starts_with("The elevator on B3 to B1 "));
}

#[test]
fn each_cut_off_shaft_gets_its_own_line_and_a_connected_one_none() {
    let (mut sim, _) = cut_off(GameMode::Classic);
    assert!(
        sim.tower
            .place_transport(Kind::ElevatorStandard, MID + 60, 5, 8)
            .ok
    );
    assert!(
        sim.tower
            .place_transport(Kind::ElevatorStandard, MID - 60, 1, 8)
            .ok
    );
    sim.nudge_cut_off_shafts();
    // The shaft from the lobby connects both others, so none is cut off.
    assert_eq!(count(&sim), 0);
    let (mut sim, _) = cut_off(GameMode::Classic);
    assert!(
        sim.tower
            .place_transport(Kind::ElevatorStandard, MID + 60, 5, 8)
            .ok
    );
    sim.nudge_cut_off_shafts();
    assert_eq!(
        count(&sim),
        2,
        "5 to 8 meets 3 to 6, but neither meets the lobby"
    );
}

#[test]
fn a_service_elevator_is_not_named() {
    let mut sim = Simulation::new_game(3, GameMode::Classic);
    sim.money = 1e12;
    lay_row(&mut sim, Kind::Lobby, 1);
    for floor in 2..=8 {
        lay_row(&mut sim, Kind::Floor, floor);
    }
    assert!(
        sim.tower
            .place_transport(Kind::ElevatorService, MID, 3, 6)
            .ok
    );
    sim.nudge_cut_off_shafts();
    assert_eq!(count(&sim), 0);
}

#[test]
fn a_shaft_named_again_only_after_it_was_connected_and_cut_off_again() {
    let (mut sim, id) = cut_off(GameMode::Classic);
    sim.nudge_cut_off_shafts();
    let link = sim
        .tower
        .place_transport(Kind::ElevatorStandard, MID - 60, 1, 3)
        .unit_id
        .expect("a link");
    sim.nudge_cut_off_shafts();
    assert!(
        !sim.cut_off_shafts_nudged.contains(&id),
        "connected: forgotten"
    );
    assert!(sim.tower.remove_transport(link).is_some());
    sim.nudge_cut_off_shafts();
    assert_eq!(count(&sim), 2, "cut off again, so named again");
}

#[test]
fn the_named_shafts_ride_the_save() {
    let (mut sim, id) = cut_off(GameMode::Modern);
    sim.nudge_cut_off_shafts();
    let save = sim.serialize();
    assert_eq!(save["nudged"], json!([format!("cutOffShaft:{id}")]));
    let mut loaded = deserialize(&save).expect("the save loads");
    assert!(loaded.cut_off_shafts_nudged.contains(&id));
    let before = count(&loaded);
    loaded.nudge_cut_off_shafts();
    assert_eq!(count(&loaded), before, "a reload does not name it again");
    // A save from before the notice has no such name, and names it once.
    let mut old = save.clone();
    old.as_object_mut().unwrap().remove("nudged");
    let mut fresh = deserialize(&old).expect("the old save loads");
    fresh.nudge_cut_off_shafts();
    assert_eq!(count(&fresh), before + 1);
}
