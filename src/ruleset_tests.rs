//! The ruleset hook: the phases run in the documented order, as often as the
//! clock crosses them; a ruleset that does nothing leaves the game exactly
//! as it is with none; and the slot behaves as `ruleset.rs` says.

use std::sync::{Arc, Mutex};

use super::Ruleset;
use crate::clock::GameMode;
use crate::events::PendingChoice;
use crate::facilities::Kind;
use crate::sim::Simulation;
use crate::tower::UnitState;

/// What a recording ruleset saw, shared with the test that installed it.
type Calls = Arc<Mutex<Vec<&'static str>>>;

/// Writes down each hook it is called with.
struct Recorder(Calls);

impl Recorder {
    fn note(&self, phase: &'static str) {
        self.0.lock().expect("one test thread").push(phase);
    }
}

impl Ruleset for Recorder {
    fn before_moves(&mut self, _: &mut Simulation, _: f64) {
        self.note("before_moves");
    }
    fn after_moves(&mut self, _: &mut Simulation, _: f64) {
        self.note("after_moves");
    }
    fn before_hour(&mut self, _: &mut Simulation) {
        self.note("before_hour");
    }
    fn after_hour(&mut self, _: &mut Simulation) {
        self.note("after_hour");
    }
    fn before_day(&mut self, _: &mut Simulation) {
        self.note("before_day");
    }
    fn after_day(&mut self, _: &mut Simulation) {
        self.note("after_day");
    }
}

/// A ruleset that overrides nothing.
struct Inert;

impl Ruleset for Inert {}

fn recording(sim: &mut Simulation) -> Calls {
    let calls = Calls::default();
    assert!(sim
        .set_ruleset(Some(Box::new(Recorder(calls.clone()))))
        .is_none());
    calls
}

/// A new game at 07:00 runs that hour's work on its first step; past it, at
/// 07:30, the next hour's phases come only when the clock crosses 08:00.
fn settled(seed: u32, mode: GameMode) -> Simulation {
    let mut sim = Simulation::new_game(seed, mode);
    sim.tick(30.0);
    sim
}

fn taken(calls: &Calls) -> Vec<&'static str> {
    std::mem::take(&mut *calls.lock().expect("one test thread"))
}

/// A lobby, offices on floors 2 to 8 with their workers in, Security on
/// floor 2 and one elevator, at three stars: a tower with people moving,
/// rent coming in and the daily emergencies roll live.
fn busy(mode: GameMode) -> Simulation {
    let mut sim = Simulation::new_game(41, mode);
    sim.money = 1e9;
    sim.star = 3;
    for x in 160..240 {
        assert!(sim.build(Kind::Lobby, 1, x).ok);
    }
    for f in 2..=8 {
        for x in 160..240 {
            assert!(sim.build(Kind::Floor, f, x).ok);
        }
        for x in [164, 174, 184, 214, 224] {
            assert!(sim.build(Kind::Office, f, x).ok, "office on {f} at {x}");
        }
    }
    assert!(sim.build(Kind::Security, 2, 194).ok);
    assert!(sim.build_transport(Kind::ElevatorStandard, 204, 1, 8).ok);
    for u in sim.tower.units.iter_mut() {
        if u.state == UnitState::Construction {
            u.state = UnitState::Empty;
        }
        if u.kind == Kind::Office {
            let staff = if mode == GameMode::Modern { 0 } else { 6 };
            (u.state, u.ever_occupied, u.occupants) = (UnitState::Occupied, true, staff);
        }
    }
    sim
}

#[test]
fn a_step_into_a_new_day_calls_each_phase_once_in_order() {
    let mut sim = Simulation::new_game(1, GameMode::Classic);
    // 07:00 on day 0, on to 23:30.
    sim.tick(16.5 * 60.0);
    let calls = recording(&mut sim);
    sim.tick(30.0);
    assert_eq!(sim.clock.minute_of_day(), 0.0);
    assert_eq!(
        taken(&calls),
        [
            "before_moves",
            "after_moves",
            "before_hour",
            "after_hour",
            "before_day",
            "after_day"
        ]
    );
}

#[test]
fn a_step_inside_an_hour_calls_only_the_moves() {
    let mut sim = settled(1, GameMode::Modern);
    let calls = recording(&mut sim);
    sim.tick(20.0);
    assert_eq!(taken(&calls), ["before_moves", "after_moves"]);
}

#[test]
fn the_hooks_run_as_often_as_the_clock_crosses_their_phases() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        let mut sim = settled(3, mode);
        let calls = recording(&mut sim);
        sim.tick(3.0 * 24.0 * 60.0);
        let seen = taken(&calls);
        let count = |phase| seen.iter().filter(|&&p| p == phase).count();
        assert_eq!(count("before_day"), 3, "{mode:?}");
        assert_eq!(count("after_day"), 3, "{mode:?}");
        assert_eq!(count("before_hour"), 72, "{mode:?}");
        assert_eq!(count("after_hour"), 72, "{mode:?}");
        // Steps never cross an hour and are at most 30 minutes long.
        assert_eq!(count("before_moves"), 144, "{mode:?}");
        assert_eq!(count("after_moves"), 144, "{mode:?}");
    }
}

#[test]
fn a_ruleset_that_does_nothing_leaves_the_game_as_it_is_with_none() {
    for mode in [GameMode::Classic, GameMode::Modern] {
        let mut plain = busy(mode);
        let mut hooked = busy(mode);
        hooked.set_ruleset(Some(Box::new(Inert)));
        // Unevenly, so steps of every length run.
        for dt in [7.0, 45.0, 1440.0, 3.5, 2880.0, 600.0] {
            plain.tick(dt);
            hooked.tick(dt);
        }
        assert_eq!(hooked.serialize(), plain.serialize(), "{mode:?}");
        assert_eq!(hooked.log.len(), plain.log.len(), "{mode:?}");
    }
}

#[test]
fn the_moves_hooks_hold_still_with_the_crowd_during_a_bomb_search() {
    let mut sim = busy(GameMode::Classic);
    sim.tick(60.0);
    sim.events.pending = Some(PendingChoice {
        kind: "bombThreat",
        cost: 300_000.0,
        message: String::new(),
    });
    sim.resolve_choice(false);
    assert!(sim.bomb_lockdown(), "the search locks the tower down");
    let calls = recording(&mut sim);
    sim.tick(1.0);
    assert!(sim.bomb_lockdown());
    assert!(
        taken(&calls).is_empty(),
        "nobody moves, so neither hook runs"
    );
}

#[test]
fn a_hook_that_changes_the_game_runs_with_the_whole_simulation() {
    /// Pays the tower a dollar after each day's work, and notes the day.
    struct Allowance(Calls);
    impl Ruleset for Allowance {
        fn after_day(&mut self, sim: &mut Simulation) {
            sim.money += 1.0;
            sim.record_money("offices", 1.0);
            assert!(sim.ruleset_mut().is_none(), "out of its slot while it runs");
            self.0.lock().expect("one test thread").push("after_day");
        }
    }
    let mut plain = Simulation::new_game(5, GameMode::Modern);
    let mut paid = Simulation::new_game(5, GameMode::Modern);
    let calls = Calls::default();
    paid.set_ruleset(Some(Box::new(Allowance(calls.clone()))));
    plain.tick(2.0 * 24.0 * 60.0);
    paid.tick(2.0 * 24.0 * 60.0);
    assert_eq!(paid.money - plain.money, 2.0);
    assert_eq!(taken(&calls).len(), 2);
    assert!(
        paid.ruleset_mut().is_some(),
        "back in its slot after the hook"
    );
}

#[test]
fn a_hook_that_installs_another_ruleset_leaves_that_one_in() {
    /// Hands the slot to a recorder at the first hour it sees.
    struct HandOver(Option<Calls>);
    impl Ruleset for HandOver {
        fn after_hour(&mut self, sim: &mut Simulation) {
            if let Some(calls) = self.0.take() {
                assert!(sim.set_ruleset(Some(Box::new(Recorder(calls)))).is_none());
            }
        }
    }
    let mut sim = settled(1, GameMode::Classic);
    let calls = Calls::default();
    sim.set_ruleset(Some(Box::new(HandOver(Some(calls.clone())))));
    // On to 08:00, then a step inside the hour.
    sim.tick(30.0);
    assert!(
        taken(&calls).is_empty(),
        "the recorder came in after the hour's hooks"
    );
    sim.tick(10.0);
    assert_eq!(taken(&calls), ["before_moves", "after_moves"]);
}

#[test]
fn set_ruleset_hands_back_the_one_it_replaces_and_none_removes_it() {
    let mut sim = Simulation::new_game(1, GameMode::Modern);
    assert!(sim.ruleset_mut().is_none(), "the engine installs none");
    assert!(sim.set_ruleset(Some(Box::new(Inert))).is_none());
    assert!(sim.set_ruleset(None).is_some());
    assert!(sim.ruleset_mut().is_none());
    let calls = Calls::default();
    let recorder = Recorder(calls.clone());
    sim.set_ruleset(Some(Box::new(recorder)));
    sim.set_ruleset(None);
    sim.tick(30.0);
    assert!(
        taken(&calls).is_empty(),
        "a removed ruleset is never called"
    );
}

#[test]
fn a_simulation_with_a_ruleset_is_still_send() {
    fn send<T: Send>(_: &T) {}
    let mut sim = Simulation::new_game(1, GameMode::Modern);
    sim.set_ruleset(Some(Box::new(Inert)));
    send(&sim);
}

#[test]
fn the_crate_that_installed_a_ruleset_can_read_its_own_type_back() {
    /// Counts the days it has seen.
    struct Days(u32);
    impl Ruleset for Days {
        fn after_day(&mut self, _: &mut Simulation) {
            self.0 += 1;
        }
        fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
            Some(self)
        }
    }
    let mut sim = settled(9, GameMode::Modern);
    sim.set_ruleset(Some(Box::new(Days(0))));
    sim.tick(2.0 * 24.0 * 60.0);
    let days = sim
        .ruleset_mut()
        .and_then(|r| r.as_any_mut())
        .and_then(|a| a.downcast_mut::<Days>());
    assert_eq!(days.map(|d| d.0), Some(2));
    sim.set_ruleset(Some(Box::new(Inert)));
    let opaque = sim.ruleset_mut().and_then(|r| r.as_any_mut());
    assert!(
        opaque.is_none(),
        "a ruleset that keeps the default stays opaque"
    );
}

#[test]
fn a_hook_cannot_remove_its_own_ruleset() {
    /// Tries to uninstall itself at every hour, and counts the hours.
    struct Quitter(u32);
    impl Ruleset for Quitter {
        fn after_hour(&mut self, sim: &mut Simulation) {
            self.0 += 1;
            assert!(
                sim.set_ruleset(None).is_none(),
                "its slot is empty while it runs"
            );
        }
        fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
            Some(self)
        }
    }
    let mut sim = settled(4, GameMode::Classic);
    sim.set_ruleset(Some(Box::new(Quitter(0))));
    sim.tick(3.0 * 60.0);
    let hours = sim
        .ruleset_mut()
        .and_then(|r| r.as_any_mut())
        .and_then(|a| a.downcast_mut::<Quitter>())
        .map(|q| q.0);
    assert_eq!(hours, Some(3), "still installed, and called every hour");
}
