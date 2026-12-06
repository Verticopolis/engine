//! A closed room stands and keeps its tenant, but earns nothing, holds and
//! draws nobody, and leaves its tenant's satisfaction alone until it
//! reopens; the closure is saved, and only a standing room closes.
use crate::clock::GameMode;
use crate::facilities::Kind;
use crate::load_stream::load_save_text;
use crate::sim::Simulation;
use crate::tower::UnitState;

use super::seeded_game;
use super::simulation_economy::{built_tower, hours, X0};

/// A served floor-2 tower with `n` rented offices, and their ids.
fn offices(seed: u32, n: i64) -> (Simulation, Vec<i64>) {
    let mut sim = built_tower(seed);
    let mut ids = Vec::new();
    for i in 0..n {
        assert!(sim.build(Kind::Office, 2, X0 + 4 + i * 9).ok);
        let id = sim.tower.unit_at(2, X0 + 4 + i * 9).unwrap().id;
        let u = sim.tower.get_unit_mut(id).unwrap();
        (u.state, u.ever_occupied) = (UnitState::Occupied, true);
        ids.push(id);
    }
    (sim, ids)
}

fn rent_collected(sim: &mut Simulation) -> f64 {
    let before = sim.money;
    sim.collect_rent();
    sim.money - before
}

#[test]
fn a_closed_office_pays_no_rent_and_counts_nobody_until_it_reopens() {
    let (mut sim, ids) = offices(3, 2);
    let both = rent_collected(&mut sim);
    let pop = sim.population();
    assert!(both > 0.0 && pop > 0);

    assert!(sim.close_room(ids[0]));
    assert!(sim.is_room_closed(ids[0]) && !sim.is_room_closed(ids[1]));
    let u = sim.tower.get_unit(ids[0]).unwrap();
    assert_eq!(
        u.shown_state(),
        UnitState::Occupied,
        "the company keeps its lease"
    );
    assert!(!u.is_operational() && !u.is_present() && !u.is_tenanted() && u.is_dormant());
    assert_eq!(
        rent_collected(&mut sim),
        both / 2.0,
        "only the open office pays"
    );
    assert_eq!(sim.population(), pop / 2);

    assert!(sim.reopen_room(ids[0]));
    assert!(!sim.is_room_closed(ids[0]));
    assert_eq!(rent_collected(&mut sim), both);
    assert_eq!(sim.population(), pop);
}

#[test]
fn a_closed_rooms_tenant_neither_sours_nor_leaves() {
    let (mut sim, ids) = offices(5, 1);
    let id = ids[0];
    sim.tower.get_unit_mut(id).unwrap().satisfaction = 0.0;
    assert!(sim.close_room(id));
    hours(&mut sim, 72);
    let u = sim.tower.get_unit(id).unwrap();
    assert_eq!(u.state, UnitState::Closed);
    assert_eq!(
        u.shown_state(),
        UnitState::Occupied,
        "no notice while closed"
    );
    assert_eq!(u.satisfaction, 0.0, "the hourly pass leaves it alone");
    assert!(sim.reopen_room(id));
    assert_eq!(sim.tower.get_unit(id).unwrap().state, UnitState::Occupied);
    hours(&mut sim, 1);
    assert_ne!(
        sim.tower.get_unit(id).unwrap().satisfaction,
        0.0,
        "reopened, the hourly pass reads the tenant again"
    );
}

#[test]
fn only_a_standing_room_closes_and_only_a_closed_one_reopens() {
    let (mut sim, ids) = offices(7, 1);
    let tile = sim.tower.unit_at(2, X0 + 30).unwrap().id;
    assert!(!sim.close_room(-5), "no such unit");
    assert!(!sim.close_room(tile), "a floor tile");
    assert!(!sim.reopen_room(ids[0]), "not closed");
    for state in [UnitState::Construction, UnitState::Fire, UnitState::Gutted] {
        sim.tower.get_unit_mut(ids[0]).unwrap().state = state;
        assert!(!sim.close_room(ids[0]), "{state:?}");
    }
    sim.tower.get_unit_mut(ids[0]).unwrap().state = UnitState::Occupied;
    assert!(sim.close_room(ids[0]));
    assert!(!sim.close_room(ids[0]), "already closed");
    assert!(!sim.is_room_closed(tile) && !sim.is_room_closed(-5));
}

#[test]
fn a_closure_saves_and_reads_back_and_an_open_room_saves_no_key() {
    let (mut sim, ids) = offices(9, 2);
    assert!(sim.close_room(ids[1]));
    let saved = sim.tower.get_unit(ids[1]).unwrap().serialize();
    assert_eq!(saved["closed"], true);
    assert_eq!(
        saved["state"], "occupied",
        "the save names the state it reopens to"
    );
    assert!(sim
        .tower
        .get_unit(ids[0])
        .unwrap()
        .serialize()
        .get("closed")
        .is_none());
    let text = serde_json::to_string(&sim.serialize()).unwrap();
    let back = load_save_text(text.as_bytes()).expect("the save reads back");
    assert!(back.is_room_closed(ids[1]) && !back.is_room_closed(ids[0]));
    assert_eq!(serde_json::to_string(&back.serialize()).unwrap(), text);
    // A save that closes what cannot close loads it open.
    let mut bad = sim.serialize();
    for u in bad["units"].as_array_mut().unwrap() {
        if u["id"] == ids[1] {
            u["state"] = serde_json::json!("gutted");
        }
    }
    let back = crate::load::deserialize(&bad).expect("the save reads");
    assert_eq!(
        back.tower.get_unit(ids[1]).unwrap().state,
        UnitState::Gutted
    );
}

#[test]
fn whatever_moves_a_room_out_of_its_closure_ends_it() {
    let (mut sim, ids) = offices(13, 1);
    assert!(sim.close_room(ids[0]));
    {
        let (u, at) = sim.tower.marked_by_id(ids[0]).unwrap();
        u.set_state(at, UnitState::Gutted);
    }
    assert_eq!(
        sim.tower.get_unit(ids[0]).unwrap().extras().reopens_as,
        None
    );
    assert!(!sim.is_room_closed(ids[0]) && !sim.reopen_room(ids[0]));
}

#[test]
fn a_room_reopens_to_the_state_it_closed_in() {
    let (mut sim, ids) = offices(15, 1);
    for state in [
        UnitState::Empty,
        UnitState::Occupied,
        UnitState::MovingIn,
        UnitState::Vacating,
        UnitState::Dirty,
        UnitState::Infested,
    ] {
        sim.tower.get_unit_mut(ids[0]).unwrap().state = state;
        assert!(sim.close_room(ids[0]), "{state:?}");
        let u = sim.tower.get_unit(ids[0]).unwrap();
        assert_eq!(u.shown_state(), state);
        assert!(!u.is_operational() && !u.is_present() && !u.is_tenanted() && u.is_dormant());
        assert!(sim.reopen_room(ids[0]));
        assert_eq!(sim.tower.get_unit(ids[0]).unwrap().state, state);
    }
}

#[test]
fn closing_a_hotel_room_sends_its_guests_off_unpaid_and_lets_it_to_nobody() {
    let mut sim = seeded_game(11, GameMode::Classic);
    sim.money = 1e9;
    sim.star = 3;
    let x = X0 + 4;
    for i in 0..40 {
        sim.tower.place(Kind::Floor, 2, X0 + i);
    }
    assert!(sim.build_transport(Kind::ElevatorStandard, X0, 1, 2).ok);
    assert!(sim.build(Kind::HotelSingle, 2, x).ok);
    let id = sim.tower.unit_at(2, x).unwrap().id;
    {
        let u = sim.tower.get_unit_mut(id).unwrap();
        (u.state, u.occupants, u.ever_occupied) = (UnitState::Asleep, 1, true);
    }
    assert!(sim.close_room(id));
    let u = sim.tower.get_unit(id).unwrap();
    assert_eq!((u.shown_state(), u.occupants), (UnitState::Empty, 0));
    for _ in 0..5 {
        sim.tick(24.0 * 60.0);
        assert_eq!(
            sim.tower.get_unit(id).unwrap().state,
            UnitState::Closed,
            "no guest checks in"
        );
    }
    assert!(sim.reopen_room(id));
    assert_eq!(sim.tower.get_unit(id).unwrap().state, UnitState::Empty);
}
