use super::*;
use crate::clock::GameMode;
use crate::tower::UnitState;

/// A tower in `mode` at `star` stars with a lobby, offices on 2 to 4 and,
/// when `security`, a Security office on floor 2, every room open.
fn tower(mode: GameMode, star: i64, security: bool) -> Simulation {
    let mut sim = Simulation::new_game(11, mode);
    sim.money = 1e9;
    for x in 160..220 {
        assert!(sim.build(Kind::Lobby, 1, x).ok);
    }
    for f in 2..=4 {
        for x in 160..220 {
            assert!(sim.build(Kind::Floor, f, x).ok);
        }
        assert!(sim.build(Kind::Office, f, 170).ok, "office on {f}");
    }
    sim.star = star;
    if security {
        let r = sim.build(Kind::Security, 2, 185);
        assert!(r.ok, "{:?}", r.reason);
    }
    for u in sim.tower.units.iter_mut() {
        if u.state == UnitState::Construction {
            u.state = UnitState::Empty;
        }
    }
    sim.money = 1_000_000.0;
    sim
}

#[test]
fn a_called_in_ransom_is_the_daily_rolls_offer_and_costs_nothing_to_call() {
    let mut sim = tower(GameMode::Classic, 4, true);
    let stream = sim.rng.seed();
    let logged = sim.log.len();
    assert_eq!(sim.call_in_ransom(), Ok(RANSOM));
    let p = sim
        .events
        .pending
        .as_ref()
        .expect("the call waits for an answer");
    assert_eq!((p.kind, p.cost), ("bombThreat", 300_000.0));
    assert!(p.message.contains("$300,000 ransom"), "{}", p.message);
    assert_eq!(sim.log.len(), logged + 1, "the call is logged");
    assert_eq!(
        sim.log.last().map(|l| l.text.as_str()),
        Some(p.message.as_str())
    );
    assert_eq!(sim.money, 1_000_000.0, "calling it in charges nothing");
    assert_eq!(
        sim.rng.seed(),
        stream,
        "nothing drawn from the random stream"
    );
}

#[test]
fn a_called_in_ransom_is_answered_like_the_rolls() {
    let mut paid = tower(GameMode::Classic, 4, true);
    paid.call_in_ransom().unwrap();
    paid.resolve_choice(true);
    assert_eq!(paid.money, 1_000_000.0 - RANSOM);
    assert!(paid.events.pending.is_none() && paid.events.bomb.is_none());

    let mut declined = tower(GameMode::Classic, 4, true);
    declined.call_in_ransom().unwrap();
    declined.resolve_choice(false);
    assert!(
        declined.events.bomb.is_some(),
        "Security searches for the bomb"
    );
    assert_eq!(
        declined.money, 1_000_000.0,
        "nothing is charged until it ends"
    );
}

#[test]
fn a_ransom_is_refused_where_the_roll_would_call_none_in() {
    let mut low = tower(GameMode::Classic, 3, true);
    assert_eq!(low.call_in_ransom(), Err(RansomRefusal::Stars));

    let mut bare = tower(GameMode::Classic, 4, false);
    assert_eq!(bare.call_in_ransom(), Err(RansomRefusal::Security));

    let mut waiting = tower(GameMode::Classic, 4, true);
    waiting.call_in_ransom().unwrap();
    assert_eq!(waiting.call_in_ransom(), Err(RansomRefusal::Pending));
    waiting.resolve_choice(false);
    assert_eq!(waiting.call_in_ransom(), Err(RansomRefusal::Searching));

    let mut off = tower(GameMode::Modern, 4, false);
    assert!(!off.set_emergencies(false));
    assert_eq!(off.call_in_ransom(), Err(RansomRefusal::Off));
    assert!(off.events.pending.is_none());
    assert!(off.set_emergencies(true));
    assert_eq!(
        off.call_in_ransom(),
        Ok(RANSOM),
        "Modern asks for no Security"
    );

    for (why, reason) in [
        (RansomRefusal::Pending, "pending"),
        (RansomRefusal::Stars, "stars"),
        (RansomRefusal::Off, "off"),
        (RansomRefusal::Searching, "searching"),
        (RansomRefusal::Security, "security"),
    ] {
        assert_eq!(why.reason(), reason);
    }
}
