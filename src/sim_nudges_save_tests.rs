//! The once-only notices already shown ride in the save (`nudged`,
//! `sim_nudges_save.rs`), so a reloaded tower does not show one again and
//! plays on as the tower that never reloaded (engine#183).
use crate::canonical::digest;
use crate::clock::GameMode;
use crate::load::{decode_vctower, deserialize, encode_simulation_vctower};
use crate::load_stream::{load_save_text, load_vctower_bytes};
use crate::sim::Simulation;
use crate::snapshot::state_view;
use serde_json::{json, Value};

/// The flags, in the order the save names them.
fn flags(sim: &Simulation) -> [bool; 5] {
    [
        sim.waste_nudged,
        sim.suite_parking_nudged,
        sim.office_parking_nudged,
        sim.stranded_nudged,
        sim.metro_platform_nudged,
    ]
}

fn set_flag(sim: &mut Simulation, i: usize) {
    match i {
        0 => sim.waste_nudged = true,
        1 => sim.suite_parking_nudged = true,
        2 => sim.office_parking_nudged = true,
        3 => sim.stranded_nudged = true,
        _ => sim.metro_platform_nudged = true,
    }
}

const NAMES: [&str; 5] = [
    "waste",
    "suiteParking",
    "officeParking",
    "stranded",
    "metroPlatform",
];

/// The save loaded by both readers, which must agree on the flags.
fn reload(save: &Value) -> Simulation {
    let sim = deserialize(save).expect("the save loads");
    let streamed = load_save_text(save.to_string().as_bytes()).expect("the save streams");
    assert_eq!(flags(&streamed), flags(&sim), "the streamed reader");
    sim
}

#[test]
fn each_flag_rides_the_save_by_its_name() {
    for (i, name) in NAMES.iter().enumerate() {
        let mut sim = Simulation::new_game(5, GameMode::Modern);
        set_flag(&mut sim, i);
        let save = sim.serialize();
        assert_eq!(save["nudged"], json!([name]), "{name}");
        let mut want = [false; 5];
        want[i] = true;
        assert_eq!(flags(&reload(&save)), want, "{name}");
    }
    let mut sim = Simulation::new_game(5, GameMode::Classic);
    for i in 0..5 {
        set_flag(&mut sim, i);
    }
    let save = sim.serialize();
    assert_eq!(save["nudged"], json!(NAMES));
    assert_eq!(flags(&reload(&save)), [true; 5]);
    // The `.vctower` file the host writes carries them too.
    let file = encode_simulation_vctower(&sim, "test", 0.0).expect("encodes");
    let loaded = load_vctower_bytes(&file, None).expect("the file loads");
    assert_eq!(flags(&loaded), [true; 5]);
}

#[test]
fn a_tower_with_no_notice_shown_saves_no_key() {
    let sim = Simulation::new_game(5, GameMode::Modern);
    assert!(sim.serialize().get("nudged").is_none());
}

#[test]
fn an_older_or_odd_save_loads_with_only_the_flags_it_names() {
    let mut save = Simulation::new_game(5, GameMode::Modern).serialize();
    assert_eq!(flags(&reload(&save)), [false; 5], "no key, as older saves");
    save["nudged"] = json!("stranded");
    assert_eq!(flags(&reload(&save)), [false; 5], "not a list");
    save["nudged"] = json!([1, "lobby", null, "stranded", "stranded"]);
    assert_eq!(
        flags(&reload(&save)),
        [false, false, false, true, false],
        "unknown entries are skipped"
    );
}

/// A tower saved while a notice's problem stands plays on, after the reload,
/// exactly as the tower that never reloaded: the same state digest every
/// hour for a day, so the notice is not shown again. Late Game Classic has
/// a metro platform cut off and Split Tower a stranded floor; a reload
/// without the flags logged the notice a second time.
#[test]
fn a_reloaded_tower_plays_on_as_the_unbroken_one() {
    let towers = [
        (
            "late-game-classic",
            include_str!("../conformance/fixtures/late-game-classic.vctower"),
            4,
        ),
        (
            "split-tower",
            include_str!("../conformance/fixtures/split-tower.vctower"),
            3,
        ),
    ];
    for (name, text, flag) in towers {
        let raw = decode_vctower(text).expect("the fixture decodes");
        let mut unbroken = deserialize(&raw).expect("the fixture loads");
        let mut minutes = 0;
        while !flags(&unbroken)[flag] {
            unbroken.tick(1.0);
            minutes += 1;
            assert!(minutes < 24 * 60, "{name}: the notice never shows");
        }
        // An hour on, so the cut is not the minute the notice showed.
        for _ in 0..60 {
            unbroken.tick(1.0);
        }
        assert!(flags(&unbroken)[flag], "{name}: the problem still stands");
        let mut reloaded = reload(&unbroken.serialize());
        for hour in 0..24 {
            for _ in 0..60 {
                unbroken.tick(1.0);
                reloaded.tick(1.0);
            }
            assert_eq!(
                digest(&state_view(&reloaded)),
                digest(&state_view(&unbroken)),
                "{name}: hour {hour} after the reload"
            );
        }
    }
}
