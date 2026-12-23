//! One game: [`Simulation`] holds a whole tower, its people, its money and
//! its clock, and every player command and time step goes through it.
//!
//! ```
//! use verticopolis_engine::clock::GameMode;
//! use verticopolis_engine::facilities::Kind;
//! use verticopolis_engine::sim::Simulation;
//!
//! let mut sim = Simulation::new_game(42, GameMode::Classic);
//! for x in 100..124 {
//!     sim.build(Kind::Lobby, 1, x);
//! }
//! sim.tick(60.0);
//! assert!(sim.money < verticopolis_engine::sim::STARTING_MONEY);
//! ```

use indexmap::IndexSet;
use serde_json::Value;

use crate::crowd::fasthash::FastMap;

use crate::clock::{resolve_calendar, CalendarKind, Clock, GameMode};
use crate::crowd::Crowd;
use crate::dispatch::ElevatorDispatch;
use crate::events::EventSystem;
use crate::gameplay::{GameplayEvent, GameplayEvents};
use crate::housekeeping::Housekeeping;
use crate::ledger::Ledger;
use crate::rng::Rng;
use crate::sim_loop::{weather_for, Weather};
use crate::telemetry::ElevatorTelemetry;
use crate::tower::Tower;

#[doc(hidden)]
#[derive(Clone, Copy, Debug, Default)]
pub struct MoveIns {
    pub offices: i64,
    pub condos: i64,
    pub rooms: i64,
    pub fitness: i64,
    pub clinic: i64,
    pub rentals: i64,
}

/// The newest save format version this engine writes. It loads every older
/// version back to the oldest one [`crate::identity::identity`] names.
///
/// Version 8 adds `lobbyHeights` (#308), version 9 lists it per hall
/// (#2068); a save is stamped with the oldest version that reads it whole
/// ([`save_version`]): 9 with a tall lobby, which an older build refuses
/// rather than drop, else [`PLAIN_SAVE_VERSION`], which every build from 7
/// on loads. Version 10 adds a schedule's `heldBack` hours (#1546), 11 folds
/// floor tiles into runs (`save_floor_runs`), 12 a schedule's `autoTune`
/// ([`crate::schedule_auto::AUTO_TUNE_SAVE_VERSION`]), and 13 a shaft's
/// `tdtSchedule` ([`crate::tower::LEGACY_SCHEDULE_SAVE_VERSION`], #305).
pub const SAVE_VERSION: i64 = 13;
/// The version a save with a held hour and no floor run is written at.
pub const HELD_HOURS_SAVE_VERSION: i64 = 10;
/// The version a save with a tall lobby and no held hour is written at.
pub const TALL_LOBBY_SAVE_VERSION: i64 = 9;
/// The version a save with no tall lobby is written at: the format before
/// `lobbyHeights`, which it does not need.
pub const PLAIN_SAVE_VERSION: i64 = 7;

/// A save with no held hour is stamped [`TALL_LOBBY_SAVE_VERSION`] with a tall
/// lobby, else [`PLAIN_SAVE_VERSION`]; [`stamped_save_version`] also weighs the
/// held hours.
pub fn save_version(has_tall_lobby: bool) -> i64 {
    stamped_save_version(has_tall_lobby, false)
}

/// A save with no floor run is stamped [`HELD_HOURS_SAVE_VERSION`] when a
/// schedule holds an hour back (an older build runs the whole fleet there),
/// else [`TALL_LOBBY_SAVE_VERSION`] with a tall lobby, else [`PLAIN_SAVE_VERSION`].
pub fn stamped_save_version(has_tall_lobby: bool, holds_an_hour_back: bool) -> i64 {
    if holds_an_hour_back {
        HELD_HOURS_SAVE_VERSION
    } else if has_tall_lobby {
        TALL_LOBBY_SAVE_VERSION
    } else {
        PLAIN_SAVE_VERSION
    }
}
/// The money a new game starts with.
pub const STARTING_MONEY: f64 = 2_000_000.0;
/// How many messages [`Simulation::log`] keeps; the oldest goes first.
pub const LOG_RING_CAP: usize = 300;
#[doc(hidden)]
pub const LOG_SAVE_CAP: usize = LOG_RING_CAP;

/// How the game styles a message in its log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKind {
    /// News: a guest arrived, an event started.
    Info,
    /// Good news: a new star, a milestone.
    Good,
    /// Bad news: a fire, a tenant leaving.
    Bad,
    /// A payment or a charge.
    Money,
}

impl LogKind {
    /// The kind as a save writes it: `info`, `good`, `bad` or `money`.
    pub fn as_str(self) -> &'static str {
        match self {
            LogKind::Info => "info",
            LogKind::Good => "good",
            LogKind::Bad => "bad",
            LogKind::Money => "money",
        }
    }
}

/// One message in the game's log.
#[derive(Clone, Debug)]
pub struct LogEntry {
    /// The game minute it was written ([`crate::clock::Clock::minutes`]).
    pub minute: f64,
    /// The message, in American English, ready to show a player.
    pub text: String,
    /// How to style it.
    pub kind: LogKind,
}

#[doc(hidden)]
/// A cosmetic event the renderer polls: `explosionFx` and `treasureFx`
/// carry a point, `thiefFx` a floor and whether the thief was caught. The
/// sequence numbers are what the renderer compares; nothing here is saved
/// or hashed (`SimContext.trigger*`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointFx {
    pub floor: i64,
    pub x: f64,
    pub seq: i64,
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThiefFx {
    pub caught: bool,
    pub floor: i64,
    /// A tile of the stretch of floor (one tower's part of it, on a lot with
    /// several) the thief prowls.
    pub x: i64,
    pub seq: i64,
}

#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FxState {
    pub santa_seq: i64,
    pub explosion: PointFx,
    pub thief: ThiefFx,
    pub treasure: PointFx,
    pub vip_seq: i64,
}

impl Default for FxState {
    fn default() -> FxState {
        FxState {
            santa_seq: 0,
            explosion: PointFx::default(),
            thief: ThiefFx {
                caught: false,
                floor: 1,
                x: 0,
                seq: 0,
            },
            treasure: PointFx::default(),
            vip_seq: 0,
        }
    }
}

/// One game of Verticopolis.
///
/// Start one with [`Simulation::new_game`], or load one from a save with
/// [`crate::load::deserialize`]. Advance it with [`Simulation::tick`] and
/// change it only through its commands ([`build`](Simulation::build),
/// [`add_car`](Simulation::add_car), [`adjust_rent`](Simulation::adjust_rent)
/// and the rest), which apply the rules, charge the money and refuse what a
/// player could not do. The public fields are for reading; writing one skips
/// those rules.
///
/// A renderer reads the tower through [`crate::view`] or [`crate::frame`],
/// and an analytics or achievements layer drains [`Simulation::gameplay`].
pub struct Simulation {
    #[doc(hidden)]
    pub rng: Rng,
    /// The game mode, fixed when the game starts.
    pub mode: GameMode,
    /// The calendar a Modern game runs on. A Classic game always runs the canon
    /// calendar.
    pub modern_calendar: CalendarKind,
    /// Whether a new floor joins the floor next to it automatically. Only a
    /// Modern game can turn this off ([`Simulation::toggle_auto_bridge`]).
    pub auto_bridge: bool,
    /// Whether the daily roll can start a fire or call in a bomb threat
    /// ([`Simulation::set_emergencies`]). Only a Modern tower can turn it off.
    pub(crate) emergencies: bool,
    /// Whether a kind waits for its star rating before it may be built
    /// ([`Simulation::set_star_unlocks`]).
    pub(crate) star_unlocks: bool,
    /// Whether a fresh basement tile can turn up buried treasure
    /// ([`Simulation::set_buried_treasure`]).
    pub(crate) buried_treasure: bool,
    /// Whether the tower was started before saves carried a build stamp. The
    /// web game shows these towers a founder badge.
    pub founder: bool,
    /// Whether this is a free-build tower: every kind unlocked and money that
    /// never runs out ([`crate::creative`]). The save leaves it out.
    pub creative: bool,
    /// The game clock: day, hour, minute, quarter and year.
    pub clock: Clock,
    /// The people moving through the tower.
    pub crowd: Crowd,
    /// Emergencies, and the choice waiting for the player's answer.
    pub events: EventSystem,
    #[doc(hidden)]
    pub ledger: Ledger,
    /// The tower: its floors, rooms and transport. A renderer reads it through
    /// [`crate::view`] instead of walking it.
    pub tower: Tower,
    /// The player's money, in dollars. It can go negative.
    pub money: f64,
    /// The tower's rating: 1 to 5 stars, and 6 once it is a TOWER.
    pub star: i64,
    #[doc(hidden)]
    pub last_quarter_money: f64,
    #[doc(hidden)]
    /// `evaluatedTower`; `None` when the save carried no key.
    pub evaluated_tower: Option<bool>,
    #[doc(hidden)]
    /// The day the VIP inspection is due, as the save carries it (a forged
    /// save may hold a fraction, which the day comparisons then honor).
    pub vip_visit_day: f64,
    #[doc(hidden)]
    pub vip_favorable: bool,
    #[doc(hidden)]
    pub vip_visits: i64,
    #[doc(hidden)]
    pub last_vip_nag_day: i64,
    #[doc(hidden)]
    pub treasures_found: f64,
    #[doc(hidden)]
    pub extermination_due_day: Option<f64>,
    #[doc(hidden)]
    /// The infested room ids a booking billed, saved while it is due. `None`
    /// on a legacy save, which treats every infested room.
    pub extermination_room_ids: Option<Vec<i64>>,
    #[doc(hidden)]
    /// `"floor:x"` keys in insertion order.
    pub excavated: Vec<String>,
    #[doc(hidden)]
    /// This month's blockbuster cinemas by id, as saved (a forged save may hold a fraction).
    pub blockbusters: Vec<f64>,
    /// The milestone ids reached, in order. The ids are stable across versions.
    pub milestones: Vec<String>,
    /// The recent messages, oldest first, at most [`LOG_RING_CAP`] ([`crate::frame::log_since`]).
    pub log: Vec<LogEntry>,
    #[doc(hidden)]
    pub log_seq: i64,
    #[doc(hidden)]
    /// Unit ids under construction, in insertion order.
    pub constructing: IndexSet<i64>,
    // ---- loop state ----
    #[doc(hidden)]
    /// The cars mid-stop and each floor's wait estimate, saved as `dispatch`.
    pub elevators: ElevatorDispatch,
    #[doc(hidden)]
    /// `elevatorUtil` / `elevatorHourly` / `elevatorOrigins` (never saved).
    pub telemetry: ElevatorTelemetry,
    #[doc(hidden)]
    pub housekeeping: Housekeeping,
    #[doc(hidden)]
    pub weather: Weather,
    #[doc(hidden)]
    /// The cosmetic event counters the renderer polls (never saved).
    pub fx: FxState,
    #[doc(hidden)]
    pub last_hour: i64,
    #[doc(hidden)]
    pub last_day: i64,
    #[doc(hidden)]
    /// The day whose 10:00 last closed the shops' day (#1500); an old save loads as today.
    pub morning_venue_day: i64,
    #[doc(hidden)]
    pub last_month: i64,
    #[doc(hidden)]
    pub last_quarter: i64,
    #[doc(hidden)]
    pub on_hour_runs: i64,
    #[doc(hidden)]
    pub move_ins_today: MoveIns,
    #[doc(hidden)]
    pub waste_nudged: bool,
    #[doc(hidden)]
    pub suite_parking_nudged: bool,
    #[doc(hidden)]
    pub office_parking_nudged: bool,
    #[doc(hidden)]
    pub stranded_nudged: bool,
    #[doc(hidden)]
    pub metro_platform_nudged: bool,
    /// The passenger elevators already named as cut off from the lobby.
    #[doc(hidden)]
    pub cut_off_shafts_nudged: std::collections::BTreeSet<i64>,
    /// The waiting lines, (shaft, floor), already named as past an hour.
    #[doc(hidden)]
    pub long_lines_nudged: std::collections::BTreeSet<(i64, i64)>,
    #[doc(hidden)]
    /// `floorReachable` memo keyed by tower revision.
    pub reach_memo: (i64, FastMap<i64, bool>),
    #[doc(hidden)]
    /// `noiseMemo`: unit id to `noiseAfflicted`, keyed by tower revision.
    pub noise_memo: (i64, crate::crowd::fasthash::FastMap<i64, bool>),
    #[doc(hidden)]
    /// The inspector's demand map memo (never saved; see
    /// `diagnostics/memo.rs`).
    pub diag_memo: crate::diagnostics::DiagMemo,
    #[doc(hidden)]
    /// The saved camera view (inert cargo the save carries).
    pub view: Option<Value>,
    /// The gameplay events since the host last drained them. Call
    /// `sim.gameplay.drain()` after each frame. Never saved.
    pub gameplay: GameplayEvents,
    #[doc(hidden)]
    /// The open extend gesture (#990) as `(id, bottom, top)`: the shaft and
    /// the furthest span the gesture has paid for (never saved, and not in
    /// the state view; see `begin_extend`).
    pub extend_gesture: Option<(i64, i64, i64)>,
    /// The installed ruleset, if any (`ruleset.rs`); never saved.
    pub(crate) ruleset: Option<Box<dyn crate::ruleset::Ruleset>>,
    /// Whether a step of play has run since the tower was founded or loaded,
    /// which closes the setup window ([`crate::setup`]). Never saved.
    pub(crate) clock_ran: bool,
}

impl Simulation {
    #[doc(hidden)]
    // `new Simulation(seed, mode, modernCalendar, startUnbridged)`.
    pub fn new(
        seed: u32,
        mode: GameMode,
        modern_calendar: CalendarKind,
        start_unbridged: bool,
    ) -> Simulation {
        let modern_calendar = if mode.lets_player_choose_calendar() {
            modern_calendar
        } else {
            CalendarKind::RealWorld
        };
        Simulation {
            rng: Rng::new(seed),
            mode,
            modern_calendar,
            auto_bridge: if mode.bridging_toggleable() {
                !start_unbridged
            } else {
                true
            },
            emergencies: true,
            star_unlocks: true,
            buried_treasure: true,
            founder: false,
            creative: false,
            clock: Clock::new(0.0, resolve_calendar(mode, modern_calendar)),
            crowd: Crowd::new(seed),
            events: EventSystem::new(seed),
            ledger: Ledger::new(),
            tower: {
                let mut t = Tower::new();
                t.allows_escalator_on_office_floors = mode.escalators_on_office_floors();
                t.mode = mode;
                t
            },
            money: STARTING_MONEY,
            star: 1,
            last_quarter_money: 0.0,
            evaluated_tower: Some(false),
            vip_visit_day: -1.0,
            vip_favorable: false,
            vip_visits: 0,
            last_vip_nag_day: -100,
            treasures_found: 0.0,
            extermination_due_day: None,
            excavated: Vec::new(),
            blockbusters: Vec::new(),
            milestones: Vec::new(),
            log: Vec::new(),
            log_seq: 0,
            constructing: IndexSet::new(),
            elevators: ElevatorDispatch::new(),
            telemetry: ElevatorTelemetry::default(),
            housekeeping: Housekeeping::default(),
            weather: weather_for(0),
            fx: FxState::default(),
            last_hour: -1,
            last_day: 0,
            morning_venue_day: -1,
            last_month: -1,
            last_quarter: -1,
            on_hour_runs: 0,
            move_ins_today: MoveIns::default(),
            waste_nudged: false,
            suite_parking_nudged: false,
            office_parking_nudged: false,
            stranded_nudged: false,
            metro_platform_nudged: false,
            cut_off_shafts_nudged: Default::default(),
            long_lines_nudged: Default::default(),
            extermination_room_ids: None,
            reach_memo: (-1, Default::default()),
            noise_memo: (-1, Default::default()),
            diag_memo: Default::default(),
            view: None,
            gameplay: GameplayEvents::default(),
            extend_gesture: None,
            ruleset: None,
            clock_ran: false,
        }
    }

    /// Records a change to `money` in today's ledger, under `cat`: one of
    /// the ledger's categories (`offices`, `condos`, `hotels`, `retail`,
    /// `food`, `entertainment`, `upkeep`), a payment positive and a charge
    /// negative. It does not change `money`; code that changes `money`
    /// records the same amount here, so the books add up.
    pub fn record_money(&mut self, cat: &'static str, amount: f64) {
        self.ledger.record(cat, amount);
    }

    /// How many people live and work in the tower: the number the star
    /// ratings count.
    pub fn population(&self) -> i64 {
        self.tower.total_population()
    }

    /// Starts a new game: an empty lot, [`STARTING_MONEY`], 07:00 on day 0.
    ///
    /// The same `seed` and the same commands give the same game. A Modern
    /// game gets the real-world calendar and automatic floor bridging; use
    /// [`Simulation::new_game_with`] to choose them.
    ///
    /// ```
    /// use verticopolis_engine::clock::GameMode;
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let sim = Simulation::new_game(7, GameMode::Modern);
    /// assert_eq!(sim.star, 1);
    /// assert_eq!(sim.population(), 0);
    /// ```
    pub fn new_game(seed: u32, mode: GameMode) -> Simulation {
        Simulation::new_game_with(seed, mode, CalendarKind::RealWorld, false)
    }

    /// Starts a new game with a choice of calendar and bridging. Both apply
    /// to a Modern game only: a Classic game always runs the canon calendar
    /// with bridging on, whatever these say.
    ///
    /// ```
    /// use verticopolis_engine::clock::{CalendarKind, GameMode};
    /// use verticopolis_engine::sim::Simulation;
    ///
    /// let sim = Simulation::new_game_with(7, GameMode::Modern, CalendarKind::Canon, true);
    /// assert!(!sim.auto_bridge);
    /// ```
    pub fn new_game_with(
        seed: u32,
        mode: GameMode,
        modern_calendar: CalendarKind,
        start_unbridged: bool,
    ) -> Simulation {
        let mut sim = Simulation::new(seed, mode, modern_calendar, start_unbridged);
        sim.emit(
            "Welcome! Lay a lobby on the ground line to open your tower.",
            LogKind::Info,
        );
        sim.gameplay
            .push(GameplayEvent::TowerFounded { mode: sim.mode });
        sim
    }

    /// Posts a line in the tower's log, stamped with the game time, as the
    /// engine's own news does: appended to the ring (the oldest line drops
    /// past its cap), never merged with an earlier one.
    pub fn emit(&mut self, text: &str, kind: LogKind) {
        self.log.push(LogEntry {
            minute: self.clock.minutes,
            text: text.to_string(),
            kind,
        });
        self.log_seq += 1;
        if self.log.len() > LOG_RING_CAP {
            self.log.remove(0);
        }
    }
}
