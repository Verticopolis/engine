use super::*;
use crate::clock::GameMode;
use crate::load::deserialize;
use crate::sim::STARTING_MONEY;

#[test]
fn before_hour_zero_it_replaces_the_funds_in_either_mode() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        let mut sim = Simulation::new_game(4, mode);
        let ledger = sim.ledger.serialize();
        let lines = sim.log.len();
        assert!(sim.before_hour_zero());
        assert_eq!(sim.set_starting_balance(450_000.0), Ok(()));
        assert_eq!(sim.money, 450_000.0, "{mode:?}");
        assert_eq!(sim.set_starting_balance(12_000_000.0), Ok(()));
        assert_eq!(
            sim.money, 12_000_000.0,
            "the last call before hour zero wins"
        );
        assert_eq!(
            sim.ledger.serialize(),
            ledger,
            "a starting balance is not income"
        );
        assert_eq!(sim.log.len(), lines, "nor a log line");
    }
}

#[test]
fn the_first_step_of_play_closes_hour_zero_for_good() {
    let mut sim = Simulation::new_game(4, GameMode::Modern);
    sim.tick(0.0);
    assert!(sim.before_hour_zero(), "a tick of no time runs no step");
    sim.tick(1.0);
    assert!(!sim.before_hour_zero());
    let money = sim.money;
    assert_eq!(
        sim.set_starting_balance(1_000_000.0),
        Err(StartingBalanceRefusal::ClockStarted)
    );
    assert_eq!(sim.money, money, "a refusal changes nothing");
}

#[test]
fn loading_a_tower_opens_hour_zero_and_the_save_carries_nothing_for_it() {
    let mut sim = Simulation::new_game(4, GameMode::Classic);
    let fresh = sim.serialize();
    sim.tick(60.0);
    let played = sim.serialize();
    let mut back = deserialize(&played).unwrap();
    assert!(back.before_hour_zero(), "a loaded tower starts a new run");
    assert_eq!(back.set_starting_balance(3_000_000.0), Ok(()));
    let mut opened = Simulation::new_game(4, GameMode::Classic);
    opened.set_starting_balance(STARTING_MONEY).unwrap();
    assert_eq!(
        opened.serialize(),
        fresh,
        "an untouched balance leaves the save as it was"
    );
}

#[test]
fn it_refuses_amounts_off_the_bounds_or_the_step() {
    let mut sim = Simulation::new_game(4, GameMode::Classic);
    for amount in [
        -1_000.0,
        STARTING_BALANCE_MAX + STARTING_BALANCE_STEP,
        f64::NAN,
        f64::INFINITY,
    ] {
        assert_eq!(
            sim.set_starting_balance(amount),
            Err(StartingBalanceRefusal::OutOfRange),
            "{amount}"
        );
    }
    for amount in [1.0, 999.0, 1_500.5, 2_000_500.0] {
        assert_eq!(
            sim.set_starting_balance(amount),
            Err(StartingBalanceRefusal::OffStep),
            "{amount}"
        );
    }
    assert_eq!(sim.money, STARTING_MONEY, "no refusal changed the funds");
    assert_eq!(sim.set_starting_balance(STARTING_BALANCE_MIN), Ok(()));
    assert_eq!(sim.set_starting_balance(STARTING_BALANCE_MAX), Ok(()));
    assert_eq!(sim.set_starting_balance(-0.0), Ok(()));
    assert!(
        sim.money.is_sign_positive(),
        "a negative zero is stored as zero"
    );
}

#[test]
fn a_free_build_tower_refuses_it() {
    let mut sim = Simulation::new_game(4, GameMode::Modern);
    sim.set_creative(true);
    assert_eq!(
        sim.set_starting_balance(1_000_000.0),
        Err(StartingBalanceRefusal::Creative)
    );
    sim.set_creative(false);
    assert_eq!(sim.set_starting_balance(1_000_000.0), Ok(()));
    assert_eq!(sim.money, 1_000_000.0);
}

#[test]
fn a_tower_given_a_balance_plays_the_same_as_one_that_started_with_it() {
    let mut set = Simulation::new_game(9, GameMode::Classic);
    set.set_starting_balance(5_000_000.0).unwrap();
    let mut written = Simulation::new_game(9, GameMode::Classic);
    written.money = 5_000_000.0;
    for _ in 0..48 {
        set.tick(60.0);
        written.tick(60.0);
    }
    assert_eq!(set.serialize(), written.serialize());
}

#[test]
fn each_refusal_has_a_code_and_a_reason() {
    use StartingBalanceRefusal::*;
    let all = [ClockStarted, Creative, OutOfRange, OffStep];
    let codes: Vec<_> = all.iter().map(|r| r.code()).collect();
    assert_eq!(codes, ["clockStarted", "creative", "outOfRange", "offStep"]);
    assert!(all.iter().all(|r| r.reason().ends_with('.')));
}
