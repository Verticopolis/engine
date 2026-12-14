use super::*;
use crate::clock::GameMode;
use crate::facilities::{Kind, FACILITIES};
use crate::load::deserialize;
use serde_json::Value;

fn saved(sim: &Simulation) -> Value {
    serde_json::from_str(&sim.save_text()).unwrap()
}

#[test]
fn star_unlocks_are_on_for_a_new_tower_in_either_mode() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        let sim = Simulation::new_game(3, mode);
        assert!(sim.star_unlocks());
        assert!(!sim.is_unlocked(Kind::HotelSingle));
    }
}

#[test]
fn with_the_star_unlocks_off_every_kind_the_mode_offers_is_open_and_the_funds_stay_real() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        let mut sim = Simulation::new_game(3, mode);
        let money = sim.money;
        assert!(!sim.set_star_unlocks(false));
        for f in FACILITIES.iter() {
            assert_eq!(
                sim.is_unlocked(f.kind),
                f.available_in(mode),
                "{mode:?} {:?}",
                f.kind
            );
        }
        assert_eq!(sim.money, money);
        assert_eq!(sim.star, 1, "the rating is unchanged");
        assert!(sim.set_star_unlocks(true));
        assert!(!sim.is_unlocked(Kind::HotelSingle));
    }
}

#[test]
fn a_one_star_tower_with_the_star_unlocks_off_builds_a_hotel_room_and_pays_for_it() {
    let mut sim = Simulation::new_game(9, GameMode::Classic);
    for x in 170..200 {
        assert!(sim.build(Kind::Lobby, 1, x).ok);
        assert!(sim.build(Kind::Floor, 2, x).ok);
    }
    let refused = sim.can_build(Kind::HotelSingle, 2, 172);
    assert!(!refused.ok);
    assert!(refused.reason.unwrap().contains("unlocks at"));
    sim.set_star_unlocks(false);
    let money = sim.money;
    assert!(sim.build(Kind::HotelSingle, 2, 172).ok);
    assert_eq!(sim.money, money - Kind::HotelSingle.facility().cost);
    assert_eq!(sim.star, 1);
}

#[test]
fn the_save_keeps_the_star_unlocks_off_and_leaves_the_key_out_while_they_are_on() {
    let mut sim = Simulation::new_game(3, GameMode::Modern);
    assert_eq!(saved(&sim).get("starUnlocks"), None);
    sim.set_star_unlocks(false);
    assert_eq!(saved(&sim)["starUnlocks"], Value::Bool(false));
    let back = deserialize(&saved(&sim)).unwrap();
    assert!(!back.star_unlocks());
    assert!(back.is_unlocked(Kind::HotelSingle));
    let mut plain = saved(&Simulation::new_game(3, GameMode::Modern));
    plain["starUnlocks"] = Value::Bool(true);
    assert!(
        deserialize(&plain).unwrap().star_unlocks(),
        "anything but false is on"
    );
}
