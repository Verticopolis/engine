use super::*;
use crate::clock::GameMode;
use crate::load::deserialize;
use crate::sim::STARTING_MONEY;

const MODES: [GameMode; 2] = [GameMode::Classic, GameMode::Modern];

#[test]
fn a_new_tower_starts_with_the_balance_it_is_given_in_either_mode() {
    for mode in MODES {
        let mut sim = Simulation::new_game(7, mode);
        assert_eq!(sim.start_balance(350_000.0), Ok(()), "{mode:?}");
        assert_eq!(sim.money, 350_000.0);
        let back = deserialize(&sim.serialize()).unwrap();
        assert_eq!(back.money, 350_000.0, "the save carries it");
    }
}

#[test]
fn the_balance_changes_nothing_but_the_money() {
    for mode in MODES {
        let mut plain = Simulation::new_game(7, mode);
        let mut set = Simulation::new_game(7, mode);
        set.start_balance(1_234_000.0).unwrap();
        set.money = plain.money;
        assert_eq!(set.serialize(), plain.serialize(), "{mode:?}");
        assert_eq!(set.ledger.today, plain.ledger.today, "not booked as income");
        plain.tick(24.0 * 60.0);
        set.tick(24.0 * 60.0);
        assert_eq!(set.serialize(), plain.serialize(), "and plays the same");
    }
}

#[test]
fn setting_the_new_tower_treasury_plays_exactly_as_a_tower_that_never_calls_it() {
    for mode in MODES {
        let mut plain = Simulation::new_game(11, mode);
        let mut set = Simulation::new_game(11, mode);
        set.start_balance(STARTING_MONEY).unwrap();
        for _ in 0..3 {
            plain.tick(8.0 * 60.0);
            set.tick(8.0 * 60.0);
        }
        assert_eq!(set.serialize(), plain.serialize(), "{mode:?}");
    }
}

#[test]
fn the_last_call_in_the_window_stands() {
    let mut sim = Simulation::new_game(3, GameMode::Classic);
    sim.start_balance(10_000.0).unwrap();
    sim.start_balance(20_000.0).unwrap();
    assert_eq!(sim.money, 20_000.0);
}

#[test]
fn once_a_step_runs_it_is_refused_and_changes_nothing() {
    for mode in MODES {
        let mut sim = Simulation::new_game(3, mode);
        sim.tick(1.0);
        let before = sim.serialize();
        assert_eq!(sim.start_balance(5_000.0), Err(SetupRefusal::ClockRan));
        assert_eq!(sim.serialize(), before, "{mode:?}");
        assert!(!sim.before_hour_zero());
    }
}

#[test]
fn a_tick_that_runs_no_step_leaves_the_window_open() {
    let mut sim = Simulation::new_game(3, GameMode::Modern);
    for dt in [0.0, -5.0, f64::NAN, f64::NEG_INFINITY, 1e-9] {
        sim.tick(dt);
        assert!(sim.before_hour_zero(), "tick({dt})");
    }
    assert_eq!(sim.start_balance(9_000.0), Ok(()));
}

#[test]
fn a_loaded_tower_opens_a_new_window_until_its_first_step() {
    for mode in MODES {
        let mut played = Simulation::new_game(5, mode);
        played.tick(36.0 * 60.0);
        let mut copy = deserialize(&played.serialize()).unwrap();
        assert!(copy.before_hour_zero(), "{mode:?}");
        assert_eq!(copy.start_balance(80_000.0), Ok(()));
        assert_eq!(copy.money, 80_000.0);
        copy.tick(30.0);
        assert_eq!(copy.start_balance(1_000.0), Err(SetupRefusal::ClockRan));
    }
}

#[test]
fn a_free_build_tower_refuses_it_until_free_building_is_off() {
    let mut sim = Simulation::new_game(3, GameMode::Modern);
    sim.set_creative(true);
    let funds = sim.money;
    assert_eq!(sim.start_balance(40_000.0), Err(SetupRefusal::Creative));
    assert_eq!(sim.money, funds);
    sim.set_creative(false);
    assert_eq!(sim.start_balance(40_000.0), Ok(()));
    assert_eq!(sim.money, 40_000.0);
}

#[test]
fn it_takes_the_bounds_on_the_step_and_refuses_anything_else() {
    let mut sim = Simulation::new_game(3, GameMode::Classic);
    for ok in [
        START_BALANCE_MIN,
        START_BALANCE_MAX,
        START_BALANCE_STEP,
        999_000.0,
        START_BALANCE_MAX - START_BALANCE_STEP,
    ] {
        assert_eq!(sim.start_balance(ok), Ok(()), "{ok}");
        assert_eq!(sim.money, ok);
    }
    sim.start_balance(5_000.0).unwrap();
    for bad in [
        -START_BALANCE_STEP,
        START_BALANCE_MAX + START_BALANCE_STEP,
        1.0,
        500.0,
        999_999.0,
        1_000.25,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
    ] {
        assert_eq!(
            sim.start_balance(bad),
            Err(SetupRefusal::OutOfRange),
            "{bad}"
        );
        assert_eq!(sim.money, 5_000.0, "{bad} changes nothing");
    }
}

#[test]
fn a_negative_zero_is_saved_as_zero() {
    let mut sim = Simulation::new_game(3, GameMode::Classic);
    sim.start_balance(-0.0).unwrap();
    assert!(sim.money.is_sign_positive());
    let mut zero = Simulation::new_game(3, GameMode::Classic);
    zero.start_balance(0.0).unwrap();
    assert_eq!(sim.serialize(), zero.serialize());
}

#[test]
fn each_refusal_names_its_cause() {
    assert!(SetupRefusal::ClockRan
        .reason()
        .contains("clock has run since this tower was opened"));
    assert!(SetupRefusal::Creative.reason().contains("Free building"));
    assert_eq!(
        SetupRefusal::OutOfRange.reason(),
        "A starting balance is a multiple of $1,000 from $0 to $100,000,000."
    );
}

#[test]
fn the_catalog_publishes_the_bounds_it_keeps() {
    for mode in MODES {
        let bounds = crate::catalog::catalog(mode).economy.start_balance;
        let mut sim = Simulation::new_game(3, mode);
        assert_eq!(sim.start_balance(bounds.max), Ok(()), "{mode:?}");
        assert_eq!(sim.start_balance(bounds.min), Ok(()));
        assert_eq!(
            sim.start_balance(bounds.max + bounds.step),
            Err(SetupRefusal::OutOfRange)
        );
        assert_eq!(
            sim.start_balance(bounds.min - bounds.step),
            Err(SetupRefusal::OutOfRange)
        );
        assert_eq!(bounds.step, START_BALANCE_STEP);
        assert_eq!(
            sim.start_balance(bounds.min + bounds.step / 2.0),
            Err(SetupRefusal::OutOfRange)
        );
    }
}

#[test]
fn a_new_tower_starts_at_the_rating_it_is_given_and_keeps_it() {
    for mode in MODES {
        let mut sim = Simulation::new_game(7, mode);
        let (events, lines) = (sim.gameplay.len(), sim.log.len());
        assert_eq!(sim.start_star(3), Ok(()), "{mode:?}");
        assert_eq!(sim.star, 3);
        assert_eq!(
            (sim.gameplay.len(), sim.log.len()),
            (events, lines),
            "no star is announced"
        );
        let back = deserialize(&sim.serialize()).unwrap();
        assert_eq!(back.star, 3, "the save carries it");
        sim.tick(24.0 * 60.0);
        assert_eq!(sim.star, 3, "the day's evaluation never lowers it");
    }
}

#[test]
fn from_four_stars_the_tower_has_had_its_vip_visit() {
    let mut three = Simulation::new_game(7, GameMode::Modern);
    three.start_star(3).unwrap();
    assert!(!three.vip_favorable);
    let mut four = Simulation::new_game(7, GameMode::Modern);
    four.start_star(4).unwrap();
    assert!(four.vip_favorable);
    assert_eq!(four.vip_visits, 1);
}

#[test]
fn the_rating_is_refused_outside_one_to_five_and_once_the_clock_has_run() {
    let mut sim = Simulation::new_game(7, GameMode::Classic);
    for star in [0, 6, -1] {
        assert_eq!(sim.start_star(star), Err(StartStarRefusal::OutOfRange));
    }
    assert_eq!(sim.star, 1);
    sim.tick(60.0);
    assert_eq!(sim.start_star(2), Err(StartStarRefusal::ClockRan));
    assert_eq!(sim.star, 1);
    assert!(StartStarRefusal::OutOfRange.reason().contains("1 to 5"));
}

#[test]
fn the_rating_is_never_lowered() {
    // Set twice in the window: the second, lower call is refused.
    let mut sim = Simulation::new_game(7, GameMode::Modern);
    sim.start_star(5).unwrap();
    assert_eq!(sim.start_star(3), Err(StartStarRefusal::BelowCurrent));
    assert_eq!(sim.star, 5);
    assert!(
        sim.vip_favorable,
        "the VIP visit stays with the rating it came with"
    );
    assert_eq!(sim.start_star(5), Ok(()), "its own rating is fine");

    // A loaded five-star tower opens with the window open, and keeps its stars.
    let mut loaded = deserialize(&sim.serialize()).unwrap();
    assert!(loaded.before_hour_zero());
    assert_eq!(loaded.start_star(1), Err(StartStarRefusal::BelowCurrent));
    assert_eq!(loaded.star, 5);

    // A TOWER is above every starting rating.
    let mut tower = Simulation::new_game(7, GameMode::Classic);
    tower.star = 6;
    assert_eq!(tower.start_star(5), Err(StartStarRefusal::BelowCurrent));
    assert_eq!(tower.star, 6);
    assert!(StartStarRefusal::BelowCurrent
        .reason()
        .contains("not lower"));
}
