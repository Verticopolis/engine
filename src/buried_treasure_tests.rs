use super::*;
use crate::clock::GameMode;
use crate::facilities::Kind;
use crate::load::deserialize;
use crate::rule_tests::seeded_game;
use serde_json::Value;

const MID: i64 = crate::facilities::LOT_WIDTH / 2;
const X0: i64 = MID - 20;

fn saved(sim: &Simulation) -> Value {
    serde_json::from_str(&sim.save_text()).unwrap()
}

/// A Classic tower that digs a long basement row of parking, a fresh tile
/// at each spot: the tower that turns up treasure with it on (the rule
/// suite's `digging_basement_rooms_can_turn_up_treasure`). Answers how many
/// spots were built.
fn dig(sim: &mut Simulation) -> usize {
    sim.star = 3;
    sim.money = 1e7;
    for i in 0..120 {
        sim.tower.place(Kind::Floor, 0, X0 + i);
    }
    (0..=114)
        .step_by(6)
        .filter(|i| sim.build(Kind::Parking, 0, X0 + i).ok)
        .count()
}

fn found_treasure(sim: &Simulation) -> bool {
    sim.log.iter().any(|e| e.text.contains("buried treasure"))
}

#[test]
fn buried_treasure_is_on_for_a_new_tower_in_either_mode() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        assert!(Simulation::new_game(3, mode).buried_treasure());
    }
}

#[test]
fn with_it_on_the_dig_turns_up_treasure() {
    let mut sim = seeded_game(42, GameMode::Classic);
    assert!(dig(&mut sim) > 10);
    assert!(found_treasure(&sim));
    assert!(sim.treasures_found >= 1.0);
}

#[test]
fn with_it_off_the_same_dig_finds_nothing_and_pays_only_for_what_it_built() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        let mut sim = seeded_game(42, mode);
        assert!(!sim.set_buried_treasure(false));
        let before = 1e7;
        let built = dig(&mut sim);
        assert!(built > 10, "{mode:?}");
        assert!(!found_treasure(&sim), "{mode:?}");
        assert_eq!(sim.treasures_found, 0.0, "{mode:?}");
        assert_eq!(sim.fx.treasure.seq, 0, "{mode:?}: no find to draw");
        assert!(sim.money < before, "{mode:?}: the dig still costs");
        let tiles = built * Kind::Parking.facility().width as usize;
        assert_eq!(
            sim.excavated.len(),
            tiles,
            "{mode:?}: the tiles still count as dug"
        );
    }
}

#[test]
fn the_save_keeps_it_off_and_leaves_the_key_out_while_it_is_on() {
    let mut sim = Simulation::new_game(3, GameMode::Modern);
    assert!(saved(&sim).get("buriedTreasure").is_none());
    sim.set_buried_treasure(false);
    assert_eq!(saved(&sim)["buriedTreasure"], Value::Bool(false));
    let reloaded = deserialize(&saved(&sim)).unwrap();
    assert!(!reloaded.buried_treasure());
    sim.set_buried_treasure(true);
    assert!(saved(&sim).get("buriedTreasure").is_none());
}

#[test]
fn an_older_save_without_the_key_loads_with_it_on() {
    let mut data = saved(&Simulation::new_game(5, GameMode::Classic));
    data.as_object_mut().unwrap().remove("buriedTreasure");
    let sim = deserialize(&data).unwrap();
    assert!(sim.buried_treasure());
}

#[test]
fn only_false_turns_it_off_when_a_save_is_read() {
    assert!(!loaded_buried_treasure(Some(&Value::Bool(false))));
    assert!(loaded_buried_treasure(None));
    assert!(loaded_buried_treasure(Some(&Value::Bool(true))));
    assert!(loaded_buried_treasure(Some(&Value::from(0))));
}
