use super::*;
use crate::clock::GameMode;
use crate::sim::{Simulation, STARTING_MONEY};

fn engine(mode: GameMode) -> Engine {
    Engine::of(Simulation::new_game(7, mode))
}

#[test]
fn a_start_balance_answers_the_change_and_the_balance_after() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        let mut e = engine(mode);
        let r = e.port_start_balance(500_000.0);
        assert_eq!(
            r,
            vec![1.0, 500_000.0 - STARTING_MONEY, 500_000.0],
            "{mode:?}"
        );
        assert_eq!(e.last_reason_text(), None);
        assert_eq!(e.sim.money, 500_000.0);
    }
}

#[test]
fn a_refused_start_balance_changes_nothing_and_says_why() {
    let mut e = engine(GameMode::Modern);
    let r = e.port_start_balance(0.5);
    assert_eq!(r, vec![0.0, 0.0, STARTING_MONEY]);
    assert!(e.last_reason_text().unwrap().contains("multiple of $1,000"));
    e.sim.tick(60.0);
    let money = e.sim.money;
    let before = e.sim.serialize();
    assert_eq!(e.port_start_balance(1_000.0), vec![0.0, 0.0, money]);
    assert!(e
        .last_reason_text()
        .unwrap()
        .contains("clock has run since this tower was opened"));
    assert_eq!(e.sim.serialize(), before);
}

#[test]
fn a_loaded_tower_takes_a_start_balance_until_it_plays() {
    let mut e = engine(GameMode::Classic);
    e.sim.tick(90.0);
    let save = e.sim.serialize().to_string();
    assert_eq!(e.port_load_save(&save)[0], 1.0);
    assert_eq!(e.port_start_balance(42_000.0)[0], 1.0);
    assert_eq!(e.sim.money, 42_000.0);
}

#[test]
fn a_free_build_tower_refuses_a_start_balance() {
    let mut e = engine(GameMode::Modern);
    e.port_set_creative(true);
    assert_eq!(e.port_start_balance(42_000.0)[0], 0.0);
    assert!(e.last_reason_text().unwrap().contains("Free building"));
    e.port_set_creative(false);
    assert_eq!(e.port_start_balance(42_000.0)[0], 1.0);
}

#[test]
fn the_window_read_follows_the_first_step_and_a_load() {
    let mut e = engine(GameMode::Classic);
    assert!(e.port_before_hour_zero());
    e.sim.tick(0.0);
    assert!(e.port_before_hour_zero(), "a tick that runs no step");
    e.sim.tick(60.0);
    assert!(!e.port_before_hour_zero());
    let save = e.sim.serialize().to_string();
    assert_eq!(e.port_load_save(&save)[0], 1.0);
    assert!(e.port_before_hour_zero(), "a load opens a new window");
}

#[test]
fn the_layout_names_the_start_balance_record() {
    let mut layout = crate::view::layout_json();
    crate::wasm::port::add_records(&mut layout);
    let slots = layout["records"]["startBalance"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(slots, ["status", "delta", "balance"]);
    let mut e = engine(GameMode::Modern);
    let done = e.port_start_balance(64_000.0);
    let refused = e.port_start_balance(0.5);
    let balance = slots.iter().position(|s| s == "balance").unwrap();
    assert_eq!(done.len(), slots.len(), "the record is the layout's length");
    assert_eq!(refused.len(), slots.len());
    assert_eq!(done[balance], 64_000.0);
    assert_eq!(
        refused[balance], 64_000.0,
        "a refusal reads the balance as it stands"
    );
}
