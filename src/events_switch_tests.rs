//! The emergencies switch (#160): off, the daily roll starts no fire and no
//! bomb threat; the rest of the day is untouched; Classic keeps them; and
//! the setting lives in the save, with every older save loading it on.
use crate::clock::{CalendarKind, GameMode};
use crate::facilities::Kind;
use crate::load_stream::load_save_text;
use crate::rng::Rng;
use crate::rule_tests::rng_state_where;
use crate::sim::Simulation;
use serde_json::Value;

/// The canon calendar's daily fire chance with no services, and the bomb
/// window past it, as `rule_tests/game_events.rs` scripts them.
const BASE_FIRE_CHANCE: f64 = 0.025;
const BOMB_WINDOW: f64 = 0.05;

/// A lobby and floor 2, Security there, and an office on each of floors 3
/// to 6, at `star` on the canon calendar.
fn tower(mode: GameMode, star: i64) -> Simulation {
    let mut sim = Simulation::new_game_with(7, mode, CalendarKind::Canon, false);
    sim.money = 1_000_000.0;
    sim.star = star;
    for x in 0..20 {
        assert!(sim.tower.place(Kind::Lobby, 1, x).ok);
        assert!(sim.tower.place(Kind::Floor, 2, x).ok);
    }
    assert!(sim.tower.place(Kind::Security, 2, 0).ok);
    for floor in 3..=6 {
        for x in 0..20 {
            assert!(sim.tower.place(Kind::Floor, floor, x).ok);
        }
        assert!(sim.tower.place(Kind::Office, floor, 0).ok);
    }
    sim
}

fn scripted(sim: &mut Simulation, script: impl Fn(&mut Rng) -> bool) {
    sim.rng.restore(rng_state_where(script));
}

/// A roll under the fire chance even with Security cutting it.
fn fire_roll(r: &mut Rng) -> bool {
    r.next() < BASE_FIRE_CHANCE * 0.4
}

/// A roll past any fire chance this tower has and inside the bomb window
/// whatever that chance is.
fn bomb_roll(r: &mut Rng) -> bool {
    (BASE_FIRE_CHANCE..BOMB_WINDOW).contains(&r.next())
}

#[test]
fn a_modern_tower_starts_with_emergencies_on_and_can_switch_them_off() {
    let mut sim = tower(GameMode::Modern, 4);
    assert!(sim.emergencies());
    assert!(!sim.set_emergencies(false));
    assert!(!sim.emergencies());
    assert!(sim.set_emergencies(true));
    assert!(sim.emergencies());
}

#[test]
fn a_classic_tower_keeps_its_emergencies() {
    let mut sim = tower(GameMode::Classic, 4);
    assert!(sim.set_emergencies(false));
    assert!(sim.emergencies());
}

#[test]
fn switched_off_the_fire_roll_starts_no_fire() {
    let mut on = tower(GameMode::Modern, 4);
    scripted(&mut on, fire_roll);
    on.maybe_random_event();
    assert_eq!(on.events.count(), 1, "the scripted roll sets a fire");
    assert_eq!(
        on.events.pending.as_ref().map(|p| p.kind),
        Some("fireRescue")
    );

    let mut off = tower(GameMode::Modern, 4);
    off.set_emergencies(false);
    scripted(&mut off, fire_roll);
    off.maybe_random_event();
    assert_eq!(off.events.count(), 0);
    assert!(off.events.pending.is_none());
}

#[test]
fn switched_off_the_bomb_roll_calls_in_no_threat() {
    let mut on = tower(GameMode::Modern, 4);
    scripted(&mut on, bomb_roll);
    on.maybe_random_event();
    assert_eq!(
        on.events.pending.as_ref().map(|p| p.kind),
        Some("bombThreat")
    );

    let mut off = tower(GameMode::Modern, 4);
    off.set_emergencies(false);
    scripted(&mut off, bomb_roll);
    off.maybe_random_event();
    assert!(off.events.pending.is_none());
    assert!(off.events.bomb.is_none());
}

/// A day with no emergency in its roll plays the same either way: the roll
/// is drawn, and the thief, the headline and the log follow as they would.
#[test]
fn a_quiet_day_is_the_same_with_the_switch_off() {
    for state in 1..200 {
        let mut on = tower(GameMode::Modern, 4);
        let mut off = tower(GameMode::Modern, 4);
        off.set_emergencies(false);
        on.rng.restore(state);
        off.rng.restore(state);
        let mut peek = Rng::new(1);
        peek.restore(state);
        if peek.next() < BASE_FIRE_CHANCE + BOMB_WINDOW {
            continue;
        }
        on.maybe_random_event();
        off.maybe_random_event();
        assert_eq!(on.rng.seed(), off.rng.seed(), "state {state}");
        assert_eq!(on.events.extra.seed(), off.events.extra.seed());
        let texts = |s: &Simulation| s.log.iter().map(|e| e.text.clone()).collect::<Vec<_>>();
        assert_eq!(texts(&on), texts(&off), "state {state}");
    }
}

/// Many days at four stars with the switch off never raise a choice, where
/// the same tower with it on does.
#[test]
fn a_thousand_days_at_four_stars_switched_off_never_ask_for_a_choice() {
    let run = |emergencies: bool| {
        let mut sim = tower(GameMode::Modern, 4);
        sim.set_emergencies(emergencies);
        let mut choices = 0;
        for _ in 0..1000 {
            sim.maybe_random_event();
            choices += usize::from(sim.events.pending.is_some());
            assert!(emergencies || sim.events.count() == 0);
            assert!(emergencies || sim.events.bomb.is_none());
        }
        choices
    };
    assert!(run(true) > 0, "the tower does roll emergencies when on");
    assert_eq!(run(false), 0);
}

/// Switched off mid-fire, the fire runs its course and its offer still
/// times out on the next roll; it just never starts another.
#[test]
fn a_fire_already_burning_runs_its_course() {
    let mut sim = tower(GameMode::Modern, 4);
    scripted(&mut sim, fire_roll);
    sim.maybe_random_event();
    assert_eq!(sim.events.count(), 1);
    sim.set_emergencies(false);
    sim.maybe_random_event();
    assert!(sim.events.pending.is_none(), "the offer timed out");
    assert!(sim.events.count() >= 1, "the fire still burns");
}

fn saved(sim: &Simulation) -> Value {
    serde_json::from_str(&sim.save_text()).unwrap()
}

#[test]
fn the_save_carries_the_switch_only_while_it_is_off() {
    let mut sim = tower(GameMode::Modern, 4);
    assert_eq!(saved(&sim).get("emergencies"), None);
    sim.set_emergencies(false);
    assert_eq!(saved(&sim)["emergencies"], Value::Bool(false));
    let back = load_save_text(sim.save_text().as_bytes()).unwrap();
    assert!(!back.emergencies());
    let again = load_save_text(back.save_text().as_bytes()).unwrap();
    assert_eq!(again.save_text(), back.save_text(), "a round trip is exact");
    assert_eq!(saved(&again)["emergencies"], Value::Bool(false));
}

/// A save from before the switch (no key) loads with emergencies on, as
/// does a Classic save someone edited to `false` and any key that is not
/// `false` itself.
#[test]
fn older_and_forged_saves_load_with_emergencies_on() {
    let edited = |mode: GameMode, value: Option<Value>| {
        let mut data = saved(&tower(mode, 4));
        match value {
            Some(v) => data["emergencies"] = v,
            None => {
                data.as_object_mut().unwrap().remove("emergencies");
            }
        }
        load_save_text(data.to_string().as_bytes())
            .unwrap()
            .emergencies()
    };
    assert!(edited(GameMode::Modern, None));
    assert!(edited(GameMode::Classic, Some(Value::Bool(false))));
    assert!(edited(GameMode::Modern, Some(Value::Bool(true))));
    assert!(edited(GameMode::Modern, Some(Value::from(0))));
    assert!(edited(GameMode::Modern, Some(Value::Null)));
    assert!(!edited(GameMode::Modern, Some(Value::Bool(false))));
}
