# Verticopolis engine in Rust

[ARCHITECTURE.md](../ARCHITECTURE.md) has the diagrams: the boundary, the
subsystems, a step of time, undo, saves and the conformance lock. This page
is the module map and the reference for the tools.

The crate at the repository root (`Cargo.toml`, `src/`, `tests/`) is the
game's simulation, written in Rust and compiled to
WebAssembly for the web game, where it is the only engine that runs. It began
as a port of the TypeScript simulation in `src/engine/`, which was deleted in
#1875; its rules are Rust tests now. Comments that name a file under
`src/engine/` point at that retired reference: read it at commit
[`a5d0048`](https://github.com/gumlark/verticopolis-web/tree/a5d004820ae620e1f70663449286bbf733772962/src/engine),
the last one before #1956 removed it. Gameplay rules, caps and tuning live
here, and a change to how the game plays lands in this crate. The crate can also
run under hosts other than the browser (a native desktop client, a plain Rust
program) while staying one simulation.

Frontends may differ. Simulations may not. The referee for that rule is the
conformance suite in `conformance/`: the port replays every scenario and
must reproduce every pinned checkpoint hash (`expected.json`) byte for byte.

## Layout

| Area | Files in `src/` |
| --- | --- |
| Core and determinism | `lib.rs`, `rng.rs` (seeded Mulberry32), `jsmath.rs` (JavaScript number semantics), `canonical.rs` (the conformance hash), `fixed_step.rs` (pacing a frame's minutes) |
| Rules and reference data | `rules.rs` and `rules/` (Classic vs Modern, `impl GameMode`, one file per domain), `facilities.rs` and `facilities/` (sizes, prices, build caps, transport pooling), `econ.rs`, `clock.rs`, `catalog.rs` and `catalog/` (everything a frontend shows) |
| The tower | `tower.rs` and `tower/` (placement, transports), `tower_index.rs`, `tower_query.rs`, `tower_query_state.rs`, `tower_removal.rs`, `build.rs`, `brush.rs` (floor and lobby painting), `schedule*.rs` (elevator schedules) |
| The simulation loop | `sim.rs` (`Simulation`), `sim_loop.rs` (`tick`), `presence.rs`, `demand.rs`, `churn.rs` and `churn/`, `star.rs`, `services.rs` (recycling, parking, extermination) |
| People and transport | `crowd/` (spawning, routing, walking, meals, staff), `dispatch.rs` (elevator cars), `housekeeping.rs` |
| Money, mood and events | `economy.rs` and `economy/`, `rent.rs`, `charges.rs`, `ledger.rs`, `satisfaction.rs` and `satisfaction/`, `noise.rs`, `events.rs`, `events_fire.rs`, `events_bomb.rs`, `gameplay.rs` (the gameplay events a host drains) |
| Undo | `undo.rs` (the steps and stacks), `undo_journal.rs` (recording a step), `sim_undo*.rs` (applying one) |
| Saves and files | `sim_save.rs`, `load.rs` and `load/` (the loader, coercion, migrations), `load_stream.rs`, `export_stream.rs`, `vctower_import.rs`, `save_delta.rs`, `fflate.rs` and `fflate/`, `tdt/` (the 1994 `.TDT` codec, see below) |
| What a host reads | `frame.rs` and `view/` (the frame layout and its reader), `render_reads.rs`, `snapshot.rs` (the hashed state view), `panels/`, `diagnostics/`, `telemetry.rs`, `identity.rs` |
| The WASM binding (feature `wasm`) | `wasm.rs`, `wasm/`, `wasm_port.rs` and `wasm_port_*.rs` (`EnginePort`), `wasm_relay.rs`, `wasm_sync.rs`, `wasm_facade_commands.rs` |
| Conformance and tools (feature `conformance`) | `scenario.rs` and `scenario/`, `suite.rs`, `bin/` (`conformance`, `dump`, `fuzz`, `tdt`, `tdt_fixtures`) |

Outside `src/`: `tests/` holds the integration tests (`independence.rs`,
`read_boundary.rs`, `api.rs` and the `.TDT` suites), `consumer/` is a small
frontend-free host, and [`API.md`](../API.md) is the host API.

Unit tests sit beside their module as `<module>_tests.rs` (or `tests.rs` in a
module folder). Every file stays under the 500-line ceiling that
CLAUDE.md sets, so a growing module splits into a
folder.

Many functions keep the names and shape of their TypeScript originals. Where
JavaScript semantics matter for the hash (`Math.round`, `Number#toString`,
Mulberry32 on wrapping 32-bit integers, insertion-ordered maps and sets) the
Rust spells them out rather than reaching for the nearest standard-library
call.

## Contributing

Every rule in [CONTRIBUTING.md](../CONTRIBUTING.md) applies here, plus:

- **Gates:** `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test`, and
  the conformance referee (see Running). CI runs them in `engine-rs.yml`.
- **No host access.** The library reads no file, clock, console, network,
  thread or process, and pulls in no unreviewed crate (`tests/independence.rs`).
- **A change to how the game plays** regenerates `conformance/expected.json`
  in the same PR (see Keeping the lock honest), and a change to the save, frame
  layout, catalog or binding asks for a crate release in its change note (see
  The crate version).
- **The web game builds the package** with `npm run wasm:build` from the
  repository root, or `bash scripts/build-engine-wasm.sh`, which also installs
  the pinned toolchain on x86_64 Linux. `npm run glue:test` runs the
  TypeScript layer's suites against the built package here, and
  gumlark/verticopolis-web's `npm run test:wasm` runs the game's suites that drive
  the engine through its package.
- **The guides follow the engine.** A change to the library source or the
  binding updates the crate and JavaScript guides
  (`docs/engine-site/guides/`) or their short READMEs where they went stale,
  or says `readmes: unchanged` in its change note (CONTRIBUTING.md, The
  engine READMEs).
- **Review:** gameplay and engine work gets `/gds-code-review`, and engine hot
  paths get the checklist in `docs/performance/hot-path-review.md`.

## Using it from another frontend

The crate guide (`docs/engine-site/guides/crate.md`, the docs site's "Rust
crate" page) is for people who build on the engine, and its quick start is
`consumer/examples/quick_start.rs`, which the `consumer` job compiles.
The crate guide, the JavaScript guide (`docs/engine-site/guides/`),
`API.md`, `ARCHITECTURE.md`, this page, the parity checklist, the canon
records and the `.TDT` pages are published at docs.verticopolis.com
(`docs/engine-site/`, whose `pages.json` lists them, rebuilt whenever they
change on `main`). [`CRATE_README.md`](../CRATE_README.md)
is the short README crates.io shows, pointing at the site.
[`API.md`](../API.md) is the page for a host that is not the web game: how to
depend on the crate, the calls a frontend makes, and what is stable.
[`packages/verticopolis-engine/README.md`](../packages/verticopolis-engine/README.md)
is the short README of the WASM package each crate release publishes to npm
(`@verticopolis/engine`), for a JavaScript host;
`.github/workflows/release-tag.yml` packs it and
`.github/workflows/engine-publish.yml` publishes it (CONTRIBUTING.md "The
registries").
`consumer/` is a small crate that depends on the engine by path and makes
those calls; CI builds and runs a copy of it outside the checkout, in the
Rust container image with no Node.js and a checkout holding only the
crate's files, `consumer/` and `conformance/` (`engine-rs.yml`, job
`consumer`), and
`tests/independence.rs` checks that the library source (the conformance
harness aside, which is behind the `conformance` feature) reaches for no
file, clock, console, network, thread or process access, compiles in
nothing from the web game's tree, and pulls in no unreviewed crate.
`tests/read_boundary.rs` keeps the tests and binaries reading only the
crate and `conformance/`, and `tests/api.rs` names the host API.

## Running

```sh
cargo test                                  # unit tests (rng, number formatting, hash)
# The referee and the tools below are the `conformance` feature.
cargo run --release --features conformance --bin conformance       # replay every scenario against expected.json
# The same referee as WebAssembly under Node's WASI (rustup target add wasm32-wasip1):
cargo build --locked --release --features conformance --bin conformance --target wasm32-wasip1
node --no-turbo-fast-api-calls scripts/conformance-wasi.mts target/wasm32-wasip1/release/conformance.wasm conformance
cargo llvm-cov --no-report test --features conformance && cargo llvm-cov --no-report run --features conformance --bin conformance \
  && cargo llvm-cov report               # what the tests and the referee reach; CI floors lines at 87%
cargo run --release --features conformance --bin dump -- starter-classic t+60   # canonical JSON of one checkpoint
cargo run --release --features conformance --bin tdt                 # replay every .TDT case against conformance/tdt-cases.json
(cd consumer && cargo test --locked && cargo run --locked --release)   # the frontend-free host (API.md)
```

## The `.TDT` codec

`src/tdt/` reads and writes the 1994 SimTower save format, and is the one
codec every frontend uses: `import_tdt(bytes, filename)` gives the
serialized game as JSON (what `load::deserialize` takes) plus the binary
walk's warnings, and `export_tdt(save_json)` gives the file bytes for a
serialized game (what `Simulation::serialize` writes). The format itself
is written up in [`docs/tdt/`](tdt/): `tdt-format.md` for what the
values mean and `tdt-byte-map.md` for every offset. Its referee is
`conformance/tdt-cases.json` (see the conformance README):
`cargo run --release --features conformance --bin tdt` prints
one line per case and exits non-zero on any mismatch; `cargo test` replays
the same table. The engine never depends on the module.

The import and export fidelity reports (what was mapped, dropped or
approximated) are not ported yet; the tallies they read from are.

## The `.vctower` container

`load::decode_vctower(text)` reads the web game's save file (the
`VCTOWER1` magic, then base64 of a raw-deflated JSON save) and
`load::encode_vctower(&save)` writes one, so a host that is not the web
game can write saves the web game opens. The encoder takes a serialized
game as a `serde_json::Value` (what `Simulation::serialize` returns), writes
it as given and returns the file bytes, or refuses a save too large to
read back (see the limits below). A save written as a player's tower
needs the stamp `SaveGame.export` adds: `load::stamp_save(&mut save,
app_version, saved_at_ms)` sets `appVersion` and `savedAt`, and
`load::encode_simulation_vctower(&sim, app_version, saved_at_ms)` serializes,
stamps and encodes a running game in one call. The engine does no file IO
and has no clock, so the host passes the build name and the time. The stamp
refuses a save the web import would refuse (no numeric `minutes` or no
`units` list), a time no JavaScript `Date` holds, and a build name the web
game reads as before 2.0, since a save stamped so, or not stamped at all,
loads as a founder's tower. A save still holding an older stamp that reads
as a founder's keeps that status as `founder: true`. A save with no stamp
looks like a fresh serialization, so load an unstamped file before writing
it again.

For the same serialized save, stamp and time, the file is the one the web
game writes, byte for byte: the magic, a newline, one line of padded
standard base64, a newline, around raw DEFLATE of the save's JSON. The JSON
is `JSON.stringify`'s text (`canonical::js_json`: keys in insertion order,
which serde_json's `preserve_order` keeps, with array-index keys first, as
in any JavaScript object), so a save parsed from the web game's JSON keeps
its key order. The compressor is `src/fflate.rs`, a line-for-line port of
fflate 0.8.3 `deflateSync` at level 1, the compressor every web writer uses
(`SaveGame.export`, `packSync`, `toTowerFile`). It is pinned by reference
vectors fflate wrote; change it only together with the fflate version in
`package-lock.json`. A save built by the engine's own `serialize` has the
engine's key order, which every reader takes, and a string holding half a
surrogate pair is written as U+FFFD where `JSON.stringify` writes the escape
(the web game repairs such strings on load and on input, so its saves hold
none). The Rust tests in `load.rs`
round-trip every web-written fixture in `conformance/fixtures/`, and
gumlark/verticopolis-web's `src/tests/integration/conformanceWasmVctower.integration.test.ts`
(part of its `npm run test:wasm`) loads each fixture in the web game, writes it with the
engine, checks the file against `SaveGame.export`'s and `toTowerFile`'s
byte for byte, reads it back through `decodeVctower`, `fromTowerFile` and
`SaveGame.import`, and checks the Founder status and the loaded state's
hash. The same file runs a randomized differential of the compressor
against fflate.

When the WASM engine runs (always, in a deployed build), the web game writes its own
saves through this writer: `SaveGame.export` and `SaveGame.packSync` hand
the stamped save JSON to `encodeVctower` (`src/storage/vctowerWriter.ts`),
and fall back to the TypeScript writer if the engine throws or writes no
`.vctower` file. A save past 8 MiB skips the engine, which would parse and
re-print it on the main thread. The timer autosave (`saveToAsync`, which compresses off
the main thread) and the desktop store's `toTowerFile` re-header keep their
own writers. The same test file checks that a file written that way is the
one the web game writes on its own.

Two limits apply to every save the engine reads or writes as JSON text.
A JavaScript string can hold half of a surrogate pair (a tower name cut
through an emoji, since the rename box counts UTF-16 units), which
`JSON.stringify` writes as a `\udxxx` escape that a Rust string cannot
hold. `load::parse_save_json` reads each such escape as U+FFFD, the
character `TextEncoder` substitutes for an unpaired surrogate, and every
engine entry point that takes save JSON goes through it: `decode_vctower`,
`fromSave`, `encodeVctower` and `exportTdt`. Such a save loads in the
engine with U+FFFD where the half character was, and the web
game repairs the same way: `parseSaveJson` (`src/storage/saveCompression.ts`)
on every save text it reads, and `wellFormed` where a name is set (the
tower-name callback), so the engine and the web game hold one tower name. And the
encoder refuses a save whose JSON is longer than 32 MiB, the cap every
reader holds to (`decode_vctower`, and on the web `inflateCapped` and
`SaveGame.import`; the web writers check it too, through `encodeSaveJson`),
since that file would only fail to load.

## The WASM binding

The crate also builds as a WebAssembly module for JavaScript hosts. The
binding (`src/wasm.rs`, behind the `wasm` cargo feature) exports one class,
`Engine`, with constructors for a new game, a serialized save and a
`.vctower` text, and methods for ticking, the build and edit commands, the
events, the tile queries, the readouts a runner checks (`mode`, `money`,
`setMoney`, `fires`), `serialize` and the two hashed views with their
digests, plus three free functions: two for the 1994 save format,
`importTdt(bytes, filename)` (JSON text `{ save, warnings }`) and
`exportTdt(saveJson)` (the file bytes), and `encodeVctower(saveJson,
appVersion, savedAtMs)`, the stamped `.vctower` text for a serialized game.
Structured values cross as JSON text; integers cross as 32-bit
values (`i32`, and `u32` for the seed and the fire count), which the
generated TypeScript sees as `number`. Beside the class, the free function
`catalog(mode)` returns the catalog (below) as canonical JSON.
Nothing in the binding simulates anything.

A text argument must be a string (or null, where the text may be left out).
Anything else (a number, a boolean, an object) is refused with a
`TypeError` before it reaches the module's memory, and the instance keeps
working (#192). wasm-bindgen's release glue has no such check, so
`wasm:build` puts it in (`refuseNonStringText` in
`packages/verticopolis-engine/src/host/glueStrings.ts`), and the build stops
if the glue no longer has the helper it goes in. A frontend that runs
wasm-bindgen on its own module built on the crate runs the same function on
that glue (`@verticopolis/engine/host/glueStrings`).

`wasm:build` runs only on the release `rust-version` names, at `.0`
(1.97.0 today), because the package's `THIRD-PARTY.json` attributes the
standard library that release links (#955). On another toolchain, install
that release and build with `RUSTUP_TOOLCHAIN=1.97.0 npm run wasm:build`.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.129   # the version Cargo.toml pins
npm run wasm:build          # cargo rustc (cdylib) for wasm32 + wasm-bindgen: the player and tooling packages below
npm run glue:test           # every scenario through the binding, the frame-day and port-edit goldens and the other glue suites (fails without the package)
```

`wasm:build` compiles the crate twice (#1057). The player build
(`--features wasm`) is the one the game ships and npm publishes: the browser
package in `wasm/pkg-web/` and the Node package in `wasm/pkg-player/`.
The tooling build (`--features tooling`, which turns `wasm` on too) adds the
binding's tier 3 ops (raw edits, scripted events and seeding calls, listed in
`packages/verticopolis-engine/src/binding/exportTiers.ts`) that the tests and the tooling harnesses
call: the Node package in `wasm/pkg/`, which the WASM suites load, and
the browser package in `wasm/pkg-web-tooling/`, which a `VC_TOOLING=1`
build and a dev serve put in place of the player's browser package. A frontend
checks its own bundle: the web game's `scripts/verify-engine-bundle.ts` fails a
production build whose engine has a tier 3 op and a tooling build whose
engine lacks one.

These packages are build output and none of them is checked in. The
TypeScript layer types the binding against the tooling build's declaration
(`tooling/node/verticopolis_engine.d.ts` in the package, `wasm/pkg/verticopolis_engine.d.ts`
in a checkout after `npm run wasm:build`, which names tier 3 too):
`packages/verticopolis-engine/src/binding/binding.ts` imports its types, so a
method added or renamed in `wasm.rs` reaches TypeScript as a type change and
`npm run layer:typecheck` fails until the layer follows. The glue suites in
`packages/verticopolis-engine/glue/` (`npm run glue:test`, with
`glue/conformanceWasm.test.ts` replaying the lock) need the built package;
CI builds it first (the engine-wasm action fails when a package file is
missing) and then runs them. Rebuild the package after any change to the
Rust source; the suites replay whatever was built last.

## The catalog

`catalog::catalog(mode)` is the reference data every frontend draws a build
menu, a price label or a placement ghost from, read out of the engine's own
tables and resolved for one mode so a frontend never applies a rule itself:
the world geometry (lot width, floor range, ground floor, lobby interval),
the economy constants a UI shows (starting money, the add-car cost and its
refund, the per-floor transport cost, upkeep and bookings, the exterminator
fees where the mode has them, whether bridging can be switched off, and the
calendars the mode runs with the factor each applies to the monthly and
quarterly figures, since a canon calendar charges a tenth of a monthly
figure every three days, and how many days apart a lease rent lands, a
quarter in Classic and a maintenance period in Modern), the
pooled caps, and per facility kind its key, name, category, size, cost, star
gate, population, attendance, flags, whether the mode can build it, build
minutes, resale refund, build cap and pool, transport span, cars and car
capacity, subtypes, rent configuration (the Classic ladder with No Rate or
the Modern band, and when it is collected), daily income, spend per customer
and service upkeep.
A value a kind does not have is present as `null`, and the shape carries
a `version` that moves when a field is added, renamed or removed.

The WASM binding returns the same JSON from `catalog(mode)`, typed by
`Catalog` in `packages/verticopolis-engine/src/catalog/catalogTypes.ts` and
read through `readCatalog` in `packages/verticopolis-engine/src/binding/catalog.ts`, which refuses a reply whose shape is not `Catalog`
(a missing or mistyped field, a negative price, a pool or ground floor
structure naming no listed kind). `conformance/catalog-digests.json` pins
each mode's canonical hash: the referee writes it from this catalog
(`cargo run --release --features conformance --bin conformance -- --update`,
with `expected.json`), and a crate test, the referee and the glue lane's
`conformanceWasm.test.ts` check against it, so a changed price or size moves the digest in the PR that
changes it. A crate test also checks that the prices the catalog quotes are
the ones the build and sell paths charge.
Presentation (display copy beyond the name, icons, pixel sizes, colors)
stays with the frontend.

The catalog gives a kind's base price. The price of one placement also
depends on the tower: the floor tiles laid under a room and, with bridging
on, the gap tiles bridged to the tower. The binding answers it with
`canBuild(kind, floor, x)`, the same dry run `build` makes first, as JSON
`{ ok, reason?, cost }`. When the placement fits, `cost` is its full price,
and a "Not enough money." refusal carries that same price. Any other refusal
carries the reason `build` would give and the facility's base price, so
placement rules the catalog does not list (the Wedding Hall on the top floor,
the ground-floor concourse, a claimed sky-lobby story, lobby floors) reach a
frontend through the engine that enforces them. The binding has no
quote for a shaft yet (backlog row `engine-independence`, #980); a native host
asks the crate's `Simulation::can_build_transport(kind, x, bottom, top)`, the
dry run `build_transport` makes first.
`conformanceWasmCanBuild.integration.test.ts` sweeps every kind over a grid
of floors and positions on new games and saved towers in both modes (two
raised to the TOWER rating, so the star-gated rules answer), with bridging on
and off where the mode allows it and money flush, short and exactly at a
price, and requires each quote to match what the build then does: accepted
or refused for the same reason, and the money it moves. The build paths
charge the same constants the catalog quotes: the
transport per-floor cost, and the lobby and floor tile prices from the
facility table.

## Hosts

How a frontend loads the package, steps it each frame and checks it is
that frontend's own documentation. The web game's is
[`docs/architecture/engine-host.md`](https://github.com/gumlark/verticopolis-web/blob/main/docs/architecture/engine-host.md)
in gumlark/verticopolis-web. The frame-day and port-edit goldens that pin the engine
as a frame loop drives it live in the glue lane (`conformance/README.md`). Gameplay events (`src/gameplay/catalog.json`,
`src/gameplay.rs`) come from the engine: `Engine.drainGameplayEvents()`
returns and clears the batch as JSON, and `Engine.gameplayEventsPending()`
says how many it holds. The TypeScript layer's typed drain is
`port/portEvents.ts` in `packages/verticopolis-engine/src/`.

## Command logs

A frontend can record a game as a command log and play it back to the same
tower on another host (#167): to share how a tower was built, to attach a
repro to a bug report, or to check a result on a host it does not trust. The
layer's `port/commandLog` module holds the format, the recorder and the
replayer; the Rust crate needs nothing new for it.

- **Recording.** `recordNewGame(mod, seed, mode)` founds a game with
  `Engine.newGame` and answers `{ port, host, log }` (`host` holds the
  frontend's own calls, below). It refuses a `seed` that is not a whole number from 0 to 4,294,967,295, which the engine would wrap and a log could not replay. The frontend uses that port
  in place of the engine's own. Every call that can change the tower, its
  clock, its undo history or what it loads is written to the log before it
  reaches the engine; reads pass straight through and are left out
  (`PORT_CALLS` places every port method, and a new port method fails the
  typecheck until it is placed). The port offers no method the port contract
  does not list, beside `stateDigest` and `free`. Recording is opt-in: a
  frontend that never calls it changes nothing, and the engine's own state,
  rolls and answers are the same either way.
- **The format** (version 1, JSON):
  `{ format: 1, engine, start: { newGame: { seed, mode } }, entries }`.
  `engine` is `engineIdentity()`: the crate version, the save, frame and
  catalog versions, the catalog digests and the conformance lock's digest.
  It holds no build hash: two builds answer the same identity when those all
  match, even if other code differs. Each entry is `[call, args]`, or
  `[call, args, times]` for the same call made `times` times in a row.
  Arguments keep their exact values: finite numbers, strings, booleans and
  null as JSON; NaN, the infinities, -0 and `undefined` as
  `{ "$": "nan" | "inf" | "-inf" | "-0" | "undefined" }`; a `Float64Array`
  or `Uint8Array` as its bytes in base64 (`{ "f64": ... }`, `{ "u8": ... }`).
  Those are the two typed arrays the port's calls take; any other typed
  array, and a plain array, is refused when it is recorded. A tagged
  argument is frozen and `log()` answers fresh lists, so editing one
  snapshot changes neither the recording nor a later snapshot.
  A save or file the frontend loads after the start is an entry like any
  other. The log holds no wall-clock time, device or player data, only the
  seed, the mode and the calls' own arguments. The `dt` a frame loop passes
  to `tick` or `advance` comes from the host's clock, and the log keeps
  those exact numbers, so the replay does not depend on that clock.
  The engine reads no date or clock of the host: the real-world calendar is
  a fixed table, chosen at founding like the rest of the game.
- **Replay.** `parseCommandLog(json, limits)` checks a log from an
  untrusted source: the format, the start, that every call is one a log
  carries (never a read, a tooling op or `free`), every argument, that no
  `tick` asks for endless time or for something that is not a number, and
  that the log stays inside `limits`. The engine steps while the time left
  is above zero, so a `tick` of a negative time, NaN, -0, minus infinity or
  no argument runs no step. It is not a no-op: like every `tick`, it still
  refills a creative tower's funds afterward. A log may hold one, it counts
  0 minutes, and it replays as the same call, refill included, so the
  digests match. The recording port refuses, before the
  log or the engine sees it, the `tick`s a replay refuses (`tickMinutes`
  holds the rule for both), so every recorded log can replay. It answers a
  frozen copy of what it read, and the replay plays the values the check
  read, each read once, so a log whose values change between reads (a getter
  or a Proxy) cannot pass the check with one call and play another. `limits` is `{ maxCalls, maxMinutes }`, both
  required and each a finite number, 0 or more: the engine runs whatever
  game time it is asked for (`tick` steps every minute it is given), so the
  caller decides how much a log may ask. `maxCalls` counts calls with their
  repeats. `maxMinutes` counts the most game time the log can run: each
  `tick`'s minutes, and `ADVANCE_MAX_MINUTES` (30, the engine's
  `MAX_CATCHUP_MINUTES`) for each `advance` that steps, since one `advance`
  never runs more than the 30 minutes it can carry.
  `replayCommandLog(mod, json, limits)` does that, refuses a log whose
  `engine` is not this engine's identity before it founds anything, plays
  the entries on a fresh engine and answers the engine, its `stateDigest()`
  and its `crowdDigest()`; the caller frees the engine.
- **Host calls.** A frontend that builds its own WebAssembly module on the
  engine crate (the engine's binding plus exports of its own that act
  through the ruleset hooks) changes the game with calls the port does not
  have, and its exports need the engine itself. It names them when it
  records: `recordNewGame(mod, seed, mode, { hostCalls })`, where
  `hostCalls` maps a name to `(engine, ...args) => unknown`, and the
  recording's `host.<name>(...args)` writes `["host:<name>", args]` to the
  log (arguments encoded as a port call's, a run of the same call merged
  with its count) before it runs the function with the engine the game runs
  on. The recorded port still has no way to the engine, so nothing reaches
  it unrecorded. `parseCommandLog(json, limits, { hostCalls })` and
  `replayCommandLog(mod, json, limits, { hostCalls })` take the same names
  (the replay also the functions, which it runs with its own engine, in
  order with the port's calls); a log naming a host call the reader was not
  given is refused before anything runs, as an unknown port call is. Each
  run of a host call, recorded or replayed, gets its own copy of its typed
  arrays, so a call that writes to one, or is handed one buffer twice,
  replays as it ran. The format stays version 1: a
  log without `host:` entries reads as before.
  A host call is the frontend's code, so the replay holds only as well as
  the call keeps this contract: it acts only through the engine it is handed
  and its arguments, the same way on every run; it checks its arguments as
  untrusted, since a replayed log chooses them; it bounds any game time or
  work it runs itself, since the limits count it as one call and no game
  minutes; and it answers a refusal, leaving the game as it was, instead of
  throwing, since a call that throws is in the log and throws again on
  replay, so that log never replays. It also runs to its end before it
  returns, since a replay runs the next entry at once: an async function is
  refused, and a call that answers a promise throws.
  The log records nothing else about the frontend's module, so a frontend
  that needs its build named keeps that beside the log.
- **Log size.** A log grows with play. A frame loop's `advance` entries
  carry the frame's own `dtMs`, which varies, so runs rarely merge into one
  entry with a count: expect about one entry a frame, some 216,000 an hour
  at 60 frames a second, and `maxMinutes` counts each stepping `advance` at
  its 30-minute cap. A recording meant to be long or replayed often can
  `tick` on a fixed step instead: equal ticks in a row merge into one entry,
  and `maxMinutes` counts their exact minutes.
- **The contract.** A log replays to the same `stateDigest()` and
  `crowdDigest()` on WASM in Node and in a browser for the engine version
  that wrote it. The state digest leaves the crowd out, so a check compares both. A release that
  changes what a log replays to, which is any change to the simulation,
  says so in its change note; a log is not portable across engine versions,
  which is why it carries the identity. The identity names the version and
  its contracts, not the build: a build made between releases that keeps the
  catalog and the conformance lock answers the same identity as the release
  before it, so a log it writes is only as portable as that build. A read that changed the tower would
  make a replay miss the recorded digest, so such a mistake shows as a
  refused log, never as a wrong one accepted. The glue suite
  `glue/commandLog.test.ts` plays recorded Classic and Modern games, the
  frontend's reads mixed in, and checks the replay's two digests.

The conformance scenarios keep their own format; a log is what a frontend
records, and a scenario is what the referee scripts.

## The referee's output

The referee prints one line per scenario: `ok`, the first divergent
checkpoint with both hashes, or the first command the port cannot run. It
exits non-zero unless every scenario matches. When a checkpoint diverges, the
`dump` binary prints the canonical JSON for that label, to compare with a run
of the build before the change.

## Keeping the lock honest

A simulation change lands in this crate, with the regenerated
`conformance/expected.json` (see `conformance/README.md`). CI runs
the referee on every change to the crate or `conformance/`, the save
fixtures in `conformance/fixtures/` included (`.github/workflows/engine-rs.yml`).

## The crate version

`version` in `Cargo.toml` moves with the engine's compatibility contract:
the conformance lock, the save version, the frame layout, view layout, catalog
and identity record versions, and the binding's interface. A pull request that
changes any of them says so in its change note (`crate:` patch or higher) and
leaves the version alone: only the release PR raises it, in `Cargo.toml`, the
lockfiles and `crateVersion` in `src/compat-record.json` (CONTRIBUTING.md,
Pull requests and Releasing).

`src/compat-record.json` pins the crate version beside the numbers that
move it, and the crate's `identity_tests.rs` holds it to the tree: its
version, save, frame layout, view layout, catalog and identity numbers must
match the crate's own, and its `lockDigest` must be the digest of the five
lock files. A pull request that moves the lock updates `lockDigest` in the
same commit (the failing test prints the new value). The record pins no
digest of the binding or the Rust `pub` API: the layer typecheck catches a
binding export the TypeScript layer does not know, and the tier a change to
either takes is a review call. An internal change that keeps all of them
is told apart by the build hash in `BUILD.json` and needs no release.

