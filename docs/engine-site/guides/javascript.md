# The JavaScript package

[`@verticopolis/engine`](https://www.npmjs.com/package/@verticopolis/engine)
is the [Verticopolis](https://verticopolis.com) simulation engine, compiled to
WebAssembly. It is the same engine the web game runs: every rule, price, cap,
command, save format and gameplay event of the tower simulation. Your code
owns everything a player sees and hears (rendering, audio, UI, input) and
drives the engine through the calls below.

The engine is written in Rust in
[`src/`](https://github.com/gumlark/verticopolis-engine/tree/main/src)
of the Verticopolis engine repository. This package is its JavaScript binding, built
by [wasm-bindgen](https://github.com/rustwasm/wasm-bindgen) once per engine
release.

- [What is in the package](#what-is-in-the-package)
- [Install](#install)
- [Quick start (Node)](#quick-start-node)
- [Quick start (browser)](#quick-start-browser)
- [How the engine talks](#how-the-engine-talks)
- [API reference](#api-reference)
- [Saves](#saves)
- [Versioning](#versioning)
- [Stability](#stability)
- [Using the Rust crate instead](#using-the-rust-crate-instead)
- [License](#license)

## What is in the package

| Path | What it is |
| --- | --- |
| `node/` | The Node build (CommonJS, also importable from ES modules). It loads the `.wasm` file next to it synchronously when you `require` it. This is the package's `main`. |
| `node/verticopolis_engine.d.ts` | The TypeScript declarations, with a doc comment on most calls. `web/verticopolis_engine.d.ts` declares the same calls plus the browser build's loader. |
| `web/` | The browser build (an ES module). Call its default export once to load the `.wasm` before you use anything else. |
| `web/BUILD.json` | The build record: the engine version, a hash of the Rust sources it was built from and a SHA-256 for each file. |
| `web/THIRD-PARTY.json` | The licenses of the Rust crates compiled into the `.wasm`, and of fflate, whose deflate the engine ports. |
| `CHANGELOG.md` | The engine changelog, one section per version. |

Both builds come from the same Rust source at the same version and run the
same simulation.

For TypeScript, the declarations use `Symbol.dispose`, so include
`esnext.disposable` (or `esnext`) in your `lib` setting, or turn on
`skipLibCheck`.

## Install

```sh
npm install @verticopolis/engine
```

The package is on [npm](https://www.npmjs.com/package/@verticopolis/engine)
and needs no token or registry setting. Each version from 1.57.2 on is
published from the repository's release workflow with an
[npm provenance statement](https://docs.npmjs.com/generating-provenance-statements),
so `npm audit signatures` can check that the package was built from the
tagged commit. 1.57.1, the first version on npm, was published by hand and
has none.

Each engine release also attaches the same package as a tarball, with a
SHA-256 checksum, to its GitHub release
([`v<version>`](https://github.com/gumlark/verticopolis-engine/releases), or
`engine-v<version>` up to 1.57.2), for
anyone who would rather not use a registry. Up to 1.57.2, two more tarballs
sat beside it, `verticopolis-engine-tooling` and
`verticopolis-engine-conformance`; from 1.58.0 the package
carries both itself (see "Test builds and the conformance suite" below).
Versions released before the package moved to npm were published only to
GitHub Packages, as `@maniator/verticopolis-engine`, and
stay there.

## Quick start (Node)

```js
const { Engine, catalog } = require("@verticopolis/engine");
// or: import { Engine, catalog } from "@verticopolis/engine";

// A new Classic game from seed 42.
const engine = Engine.newGame(42, "classic");
console.log(engine.money()); // 2000000

// Look up the office in the catalog, then lay a lobby under it and build it.
const facilities = Object.values(JSON.parse(catalog("classic")).facilities);
const office = facilities.find((f) => f.key === "office");
for (let x = 10; x < 10 + office.width; x++) engine.build("lobby", 1, x);

console.log(engine.canBuild("office", 2, 10)); // {"ok":true,"cost":44500.0}
console.log(engine.build("office", 2, 10)); // {"ok":true}

// Run one game day, one minute at a time.
for (let minute = 0; minute < 24 * 60; minute++) engine.tick(1);

for (const event of JSON.parse(engine.drainGameplayEvents())) {
  console.log(event.name, event.payload);
}
console.log(JSON.parse(engine.towerStats()));

// Save it as a .vctower file the web game can open.
const file = engine.exportVctower("my-host 1.0.0", Date.now());

engine.free();
```

## Quick start (browser)

The browser build is an ES module that fetches its `.wasm` file next to it.
Bundlers that understand `new URL("...", import.meta.url)` (Vite, webpack 5,
Parcel, esbuild with a loader) copy the file for you.

```js
import init, { Engine } from "@verticopolis/engine/web/verticopolis_engine.js";

await init(); // once, before any other call

const engine = Engine.newGame(Date.now() >>> 0, "modern");
```

`init` also takes the `.wasm` location or its bytes,
`init({ module_or_path: url })`, when you serve the file yourself, and
`initSync({ module: bytes })` loads it synchronously from bytes you already
hold.

## How the engine talks

- **One `Engine` is one game.** Create one with `Engine.newGame`,
  `Engine.fromVctower` or `Engine.fromSave`. It lives in WebAssembly memory
  that JavaScript's garbage collector does not see, so call `free()` when you
  are done with it (or declare it with `using`, since it implements
  `Symbol.dispose`).
- **Structured answers are JSON text.** Calls that answer with a record return
  a string; `JSON.parse` it. Calls that take a structured argument take it as
  JSON text too.
- **Commands answer instead of throwing.** A command a player could make
  returns `{ "ok": true }` or `{ "ok": false, "reason": "..." }`, where
  `reason` is a sentence you can show a player. Money-moving commands add the
  amount moved. An argument of the wrong shape (a fractional id, an unknown
  end or method) is refused, never rounded into a different request. Loading
  and file calls (`fromVctower`, `importTdt`, an unknown mode) throw a
  JavaScript `Error` whose message is readable by a player. A call that takes
  text throws a `TypeError` when it is given something other than a string
  (a number, a boolean, an object), and the engine keeps working.
- **The engine does no I/O.** It reads no file, clock, network or console. You
  pass in time (`tick`), files (as text or bytes) and timestamps, and you get
  bytes back to store wherever you like.
- **It is deterministic.** The same seed, the same commands and the same
  sequence of `tick` calls give the same game, on any machine and in either
  build.
- **Coordinates.** `floor` counts up from the ground floor, which is `1`.
  Floor `0` and below are basements, down to `-9`, and the top floor is
  `100`.
  Lobbies go on the ground floor and every 15th floor above it. `x` is a tile
  column, from `0` to the lot width less one (`375` tiles). The catalog's
  `world` record carries these numbers, so read them from there.
- **Modes.** `"classic"` follows the 1994 original; `"modern"` adds the
  facilities and rules the original did not have. The catalog marks each
  facility that is Modern-only.
- **Pause.** The engine has no paused state: pausing means your frontend
  stops calling `tick`, and a build still applies while it is stopped. The
  catalog's `rules.buildsWhilePaused` says whether the mode allows that.
  Classic does not, as in the original, so a Classic frontend refuses new
  placement while paused.

## API reference

The table lists the calls a frontend needs. The doc comments in
`node/verticopolis_engine.d.ts` give the exact argument rules and answer
shapes for each one.

### Starting and loading a game

| Call | What it does |
| --- | --- |
| `Engine.newGame(seed, mode, modernCalendar?, startUnbridged?)` | A new tower. `seed` is a 32-bit unsigned integer; `mode` is `"classic"` or `"modern"`; `modernCalendar` is `"realWorld"` (the default) or `"canon"`. |
| `Engine.fromVctower(text, mode?)` | Open a `.vctower` file the way the web game does: decode, migrate older saves and load. `mode` overrides the save's mode. |
| `Engine.fromVctowerBytes(bytes, mode?)` | `fromVctower` for a file's bytes (a `Uint8Array`): it also opens the binary `.vctower` file the web game writes. |
| `Engine.fromSave(json)` | Load the save JSON that `serialize()` returns. |
| `importTdt(bytes, filename)` | Read a 1994 SimTower `.TDT` file. Answers `{ save, warnings }`; pass `JSON.stringify(save)` to `Engine.fromSave`. |

### Running time

| Call | What it does |
| --- | --- |
| `tick(dtMinutes)` | Advance the game by `dtMinutes` game minutes. Any size works: the engine cuts it into steps that never skip an hour boundary. How fast game time runs against real time is your choice. |

### Player commands

| Call | Answers |
| --- | --- |
| `canBuild(kind, floor, x)` | The dry run of `build`: `{ ok, reason?, cost }`, with the full price (floor tiles and bridging included). |
| `build(kind, floor, x)` | Place a facility with its left edge at `x`. `{ ok, reason? }`. `kind` is a catalog `key` such as `"office"`, `"condo"` or `"hotelSingle"`. |
| `paintBrush(kind, floor, tilesJson)` | Lay floor or lobby tiles along a stroke in one command. `{ placed, reason? }`. |
| `setLobbyHeight(height)`, `lobbyRise(floor, x)`, `lobbyHeights()` | How many stories (1 to 3) a new lobby rises from now on, where the mode lets that floor's lobby rise (the catalog's `rules.tallSkyLobbies`; the ground lobby always may), how many a lobby tile laid at `(floor, x)` would rise now, and every lobby hall taller than one story as flat `[floor, x0, x1, height, ...]` quads, `x1` being the hall's last column. In Classic a floor has one lobby height, set by its first lobby. In Modern each hall keeps its own: a tile laid against a hall takes that hall's height, a tile that closes a gap takes the left hall's, and a new hall takes the asked height, so halls of different heights can stand side by side. A first lobby asked taller where it cannot rise is refused, with a reason. A lobby's height never changes once built, and it costs the lobby price per story. |
| `walkwayTop(kind, x, bottom, top)` | The top a stairway or escalator at column `x` asked from `bottom` to `top` is built to: out of a tall lobby (in Modern, the hall under the flight) a one-story flight climbs the whole lobby, so a build preview can draw the flight a click lays. `top` for any other kind or span. |
| `buildTransport(kind, x, bottom, top)` | Place stairs, an escalator or an elevator shaft between two floors. `{ ok, reason? }`. |
| `validateTransport(kind, x, bottom, top)` | The same check without building. |
| `addCar(id)`, `removeCar(id)` | Add or remove an elevator car, charging or refunding it. `{ ok, reason?, delta }`. |
| `extendTransport(id, end, targetFloor)` | Stretch a shaft `"up"` or `"down"`, billing the new floors. A floor the shaft cannot serve (another shaft, a lobby floor whose lobby is not built under it) stops it just short, and the answer is done with that floor's reason. |
| `removeFacility(id, method)` | Sell or bulldoze a unit or shaft by id (`"sell"` or `"bulldoze"`), paying the refund. `{ ok, reason?, delta }`. |
| `sellAt(floor, x)` | Remove whatever covers a tile. `true` when something went. |
| `adjustRent(id, dir)`, `priceUnit(id, target)`, `setNoRate(id)` | Change a room's rent: one step up (`1`) or down (`-1`), a chosen price, or off the market. |
| `pendingChoice()`, `resolveChoice(accept)` | A question the game is asking the player (a ransom, a VIP), as `{ kind, cost, message }`, and the answer to it. |
| `callFireRescue()` | Puts the fire rescue offer up again while a fire burns (the player's "Call Fire Rescue" command), as a record with its `cost`. It is refused with `none` when nothing is burning, `pending` while a question already waits and `coming` while a paid helicopter is on its way. Answer the offer with `resolveChoice`: a paid rescue does not end the fire at once, its helicopter lands about 30 game minutes later and puts it out then. `fireResponse()` reads the answer to a fire as JSON (the guards Security sends by the emergency stairs and the helicopter), read again when the frame header's `fireResponseSeq` moves. |
| `callInRansom()` | Calls in the ransom the daily roll calls in at four stars and up (a caller demands $300,000 or a bomb goes off), on the day a host picks, such as a scenario that scripts its emergencies. It answers a record with the ransom as its `cost`, takes no money and draws nothing from the random stream, and puts the same `pendingChoice()` up as the roll does, answered with `resolveChoice`: pay, or let Security search for the bomb. A call still unanswered when the next day starts is declined, as the roll's are, so one called in late in the day leaves little time to pay. It is refused where the roll would call none in: `pending` while a question already waits, `stars` below four stars, `off` while `emergencies()` is off, `searching` while Security already searches for a bomb, and `security` on a Classic tower without Security. |
| `setTowerName(name)`, `towerName()` | The tower's name. |
| `setEmergencies(on)`, `emergencies()` | Random fires and bomb threats, on by default. Turned off, the daily roll starts no fire and calls in no ransom, so the tower never puts a `pendingChoice()` to the player. A day whose roll starts no emergency plays as it would with them on, a day whose roll would have goes on to the newspaper draw, and a fire or bomb search already under way runs its course. Only a Modern tower can turn them off (the catalog's `rules.emergenciesToggleable`); in Classic the call is refused and they stay on. The tower's save keeps the setting (`"emergencies": false` while off), so a tower loads the way it was saved, and a save without the key loads with them on. `setEmergencies` answers a record whose own value is 1 when they are on. A host that shows the star duties `emergencies` and `bombThreats` can read `emergencies()` first. |
| `setCreative(on)`, `creative()` | A free-build tower: every kind the mode offers unlocked whatever the star rating, and funds that fill back up after every step of play. The save leaves it out, so turn it on again each time the tower loads. Turning it off leaves the funds where they are. `setCreative` answers a record whose own value is 1 when it is on; its delta is the top-up, not a cost or income. A Sky Bridge ignores its star bar too, so check `creative()` before showing `rules.skyBridge.minStar`. |
| `startBalance(amount)` | Setup before hour zero (#176): starts the tower with `amount` in funds, a multiple of `step` within the catalog's `economy.startBalance` (`{ min, max, step }`, both ends included, the same in both modes). The setup window opens each time a tower is founded or loaded and closes at the first step of play; a `tick` or `advance` that runs no step leaves it open. Once it closes the call is refused and changes nothing, and it is refused while free building is on (turn it off first) and outside the bounds. It may be called again while the window is open; the last call stands. It sets the balance only: the day's books are left as they are. The answer's delta is the change and its own value the balance after (the view layout's `startBalance` record names the slots); `lastReason()` says why a refusal was made. A recorded command log carries it, so a replay starts from the same balance. |
| `beforeHourZero()` | Whether the setup window is open: no step of play has run since the tower was founded or loaded, so `startBalance` is still taken. A read; a load opens the window again. |
| `startStar(star)` | Setup before hour zero, in the same window as `startBalance`: sets the tower's star rating, a whole number from 1 to 5, as a tower saved at that rating opens. From four stars the tower has had its favorable VIP visit, and the milestones it now meets are adopted without a word. Refused, changing nothing, once the window closes, outside the range, or below the tower's own rating (it never lowers a tower); `lastReason()` says why. The record's own value is the rating after (the view layout's `startStar` record). The rating only rises from there, by the mode's rules. A recorded command log carries it. |
| `setStarUnlocks(on)`, `starUnlocks()` | The tower's star unlocks, on by default. Turned off (in either mode, at any time), every kind the mode offers may be built from the start, and the Sky Bridge ignores its star bar, while the funds stay real and the stars still count for everything else: the duties, the visits, the ransom calls. For a tower a host offers whose author chose the rooms a player may build. The save keeps the setting (`"starUnlocks": false` while off), and a save without the key loads with them on. A free-build tower unlocks every kind either way. `setStarUnlocks` answers a record whose own value is 1 when they are on. |
| `setBuriedTreasure(on)`, `buriedTreasure()` | The tower's buried treasure, on by default. Turned off (in either mode, at any time), a room built on fresh basement tiles never turns up treasure: no find pays out and none is rolled, while the room still costs what it costs and the tiles still count as dug. For a tower a host offers whose money should come only from what the player builds and runs. The save keeps the setting (`"buriedTreasure": false` while off), and a save without the key loads with it on. `setBuriedTreasure` answers a record whose own value is 1 when it is on. |

### Reading the game

| Call | What it answers |
| --- | --- |
| `money()`, `mode()` | The balance and the mode. |
| `towerStats()` | The headline counters as JSON: population, money, star rating, offices, condos, hotel rooms (with how many are let, and how many of those are Twin Rooms and Suites), floors, elevators and so on. |
| `unitAt(floor, x)`, `unitDetail(id)` | The room covering a tile, and the inspector card for one room. |
| `drainGameplayEvents()` | The gameplay events since the last drain, oldest first, as `[{ name, payload }]` (`facility_placed`, `star_reached`, `fire_started`, `milestone_reached` and the rest). The names and payloads are listed in [`src/gameplay/catalog.json`](https://github.com/gumlark/verticopolis-engine/blob/main/src/gameplay/catalog.json). Drain after each frame; the buffer is bounded and `gameplayEventsDropped()` counts what it had to drop. |
| `logSince(seq)` | The tower's message log after entry `seq`, as `[{ seq, minute, text, kind }]`. A loaded tower's saved lines are numbered from 1, so `logSince(0)` lists every one of them. |
| `viewLayout()`, `viewStructure()`, `viewFrame(full)` | The renderer's view, for a host that draws the tower every frame: the layout names every slot as JSON; the structure (floors, rooms, shafts) and the per-frame state (clock, people, changed rooms, cars) come as flat number arrays read through it. |
| `personCard(id)` | One walking person's trip, for a host's person card: why they are out (a code in the layout's `personPurposes`), where the leg they are on began and where it ends (each a code in `tripPlaces` with the room's id and kind, or the floor), a housekeeper's step (`shiftSteps`), their wait, and `gaveUp` (1 for someone who gave up waiting to set out, whose leg then runs from where they stand back to where the trip began). The layout's `personCard` record names the slots. Empty once the person has left the tower. Read it while the card is open; the frame carries none of it. |
| `queueView()`, `queueLine(shaft, floor)` | The people waiting for elevators. `queueView` is every landing's line (its shaft, floor, head count and how long its front rider has waited) and every car's riders, kept for the step. `queueLine` is how far one landing's line reaches along its floor, `[from, to]` in tiles, from the shaft face to the rider standing farthest from it: lines run beside their shaft and across the shafts next to it, so this is how a host marks one line in a bank of elevators. Empty when nobody waits there. It walks the crowd, so read it on a tap, not every frame. |
| `setPeopleWindow(floorLo, floorHi, xLo, xHi)` | The floors and tiles on screen, so the next `viewFrame` calls carry only the people there (padded so every rider of a car on screen comes along). A number that is not finite clears it. A window with nobody in it, such as floors far below the lot, sends no people (the web game sends one while its zoom hides the crowd). From 512 people the frame finds them from a per-floor index the step keeps, so its cost follows the people on screen. It is the camera only: the game steps every person and nothing saves it. |
| `serialize()` | The whole game as save JSON. |
| `saveBytes(appVersion, savedAtMs)` | The same save JSON with `savedAt` and `appVersion` added as its last two keys, as UTF-8 bytes. A host that stores saves takes them this way, without holding the save as a JavaScript string. |
| `stateDigest()` | A short hash of the game state. Two engines that agree on it hold the same game. |

### Reference data and identity

| Call | What it answers |
| --- | --- |
| `catalog(mode)` | Every price, size, build cap and rule a frontend shows, for one mode, as JSON: `facilities` (one entry per kind, with its `key`, `name`, `width`, `cost`, `minStar` and so on), `world` (the lot, the floor limits and the Metro train's timetable, `metroTrain`), `economy` (with `startBalance`, the `{ min, max }` dollars `startBalance(amount)` takes, and the `calendars` a mode runs: each one's quarter, maintenance period, lease period `leasePeriodDays` and the scales it applies), `pools` (caps several kinds share; Classic adds one for party halls and theaters together, and keeps one for stairs and escalators, which Modern does not limit) and `rules` (among them `starDuties`, what each star rating starts asking of a tower as `{ star, id }` records such as `{ star: 3, id: "officeParking" }`, and `announcesStarDuties`, whether the mode's star-up message box warns of them, and `skyBridge`, the Modern sky bridge's `{ minStar, maxSpan, tileCost, looks }`, `looks` naming the looks a bridge can wear with the plain lobby first, or `null` where the mode builds none, and `elevatorSchedule`, the ranges an elevator schedule keeps to: `waitingCarResponseMax`, the largest Waiting Car Response in floors, `floorDepartureMax`, the longest Standard Floor Departure in seconds, and `floorDepartureDefault`, a new shaft's departure in seconds). Read rules from here rather than copying them into your code. |
| `engineIdentity()` | Which engine this is and which contracts it speaks: the crate version, the save version it writes and the oldest it loads, the frame layout version, the catalog version with a digest per mode, and the conformance lock digest. |

The binding exports more than this table. The rest are the web game's own
plumbing: packed number-array answers its host decodes. They can change in
any release, so build on the calls above. The test hooks and raw edits that
skip the game's charges (`setMoney`, `setCars`, `startFire` and the like) are
not in the player build: only the crate's `tooling` feature builds them, and
the package carries that build separately (below).

### Test builds and the conformance suite

The package holds two more trees beside the player build. A game that
imports neither bundles nothing from them; they only make the install
bigger.

- **`tooling/`**: the same engine built with the `tooling` feature, laid out
  like the player build (`tooling/node/` for Node, `tooling/web/` for the
  browser). It adds the test hooks and raw edits above, for test suites and
  harnesses, and never ships to players. `require("@verticopolis/engine/tooling")`
  loads the Node build; from ESM or a bundler, import
  `@verticopolis/engine/tooling/node/verticopolis_engine.js` or
  `@verticopolis/engine/tooling/web/verticopolis_engine.js`.
- **`conformance/`**: the conformance suite (scenarios, pinned checkpoint
  hashes, fixtures and cases), as files a test reads from
  `node_modules/@verticopolis/engine/conformance/`. See the
  [conformance guide](/conformance/).

### The TypeScript layer

The package also carries the TypeScript a frontend builds on, compiled to ES
modules with declarations. Each module is its own subpath, so a game imports
what it uses and bundles nothing else.

| Subpath | What it is |
| --- | --- |
| `model/*` | The engine's data shapes: units, kinds, serialized games, the view zoom limits. |
| `catalog/*` | Types for the reference data `catalog(mode)` returns. |
| `binding/*` | The typed binding (`WasmEngine`) and the tier every binding export belongs to. |
| `port/*` | The engine port: commands, reads, cards, events, and `port/frameReader`, which reads one frame (clock, crowd, tower, effects, render queries) from the port with nothing but the engine, and `port/commandLog`, which records the calls that change a game and replays them to the same `stateDigest()` and `crowdDigest()` (see [Command logs](https://github.com/gumlark/verticopolis-engine/blob/main/docs/engine.md#command-logs)). |
| `host/*` | Loading and checking an engine package: `loadEngineModule` checks the package identity it expects, and `loadEngineUnchecked` is the explicit path for local development. `host/glueStrings` exports `refuseNonStringText(glue, file)`, which puts the same text check into glue your own wasm-bindgen run writes, for a frontend that builds its own module on the crate. |
| `testing/*` | Test helpers: `mockPort(vi, answers)` builds a port of spies from your test runner's spy factory, and `catalogFor(mode)` reads the catalog fixtures. |
| `fixtures/*.json` | The catalog of each mode and a fresh engine's view layout, written from the engine itself. |
| `events/gameplayCatalog`, `events/gameplayEventRules` | The gameplay event catalog's checker and the rules it checks against; `events/gameplayEvents` holds the event types. |

None of these modules imports a renderer or any other package. They target
ES2023, so a bundler or Node 22 or later loads them as they are.

## Saves

- **`.vctower`** is the native save format, and what the web game imports and
  exports. Write one with `exportVctower(appVersion, savedAtMs)` and open one
  with `Engine.fromVctower(text)`. `appVersion` names your build; it is stored
  in the file. If you already hold save JSON, `encodeVctower(json, appVersion,
  savedAtMs)` writes the same file.
- **The binary `.vctower`** is what the web game exports from 4.0: the line
  `VCTOWER2`, a newline, then the same deflate bytes without the base64, a
  quarter smaller. `exportVctowerBytes(appVersion, savedAtMs)` writes one as
  a `Uint8Array`; `Engine.fromVctowerBytes(bytes)` and
  `loadVctowerBytes(bytes)` read either kind. Read a file the player picks as
  bytes, never as text: decoding a binary file as text changes it, and the
  text readers refuse it as damaged.
- **`.TDT`** is the 1994 SimTower format. `importTdt(bytes, filename)` reads
  one and `exportTdt(saveJson)` writes one, for towers the old format can
  hold. The catalog's `rules.exportsTo1994` says which mode's towers those
  are (Classic); a Modern tower is refused. Each elevator car's waiting floor
  travels both ways as the shaft's `schedule.homeFloors`.
- **A save holds the moment.** The save's `crowd` carries everyone in the
  building as they stand (walking, waiting, riding, at a venue, cleaning)
  and, in a Modern tower, how long riders have lately waited at each
  elevator stop (`waitsSeen`, which the routes weigh), its `dispatch` carries the elevator cars' timers mid-stop and the seats in each car the waiting estimate filled (`estimateSeats`), and its
  `housekeeping` carries the rooms cleaned today, yesterday's shift and the
  days its nudges last fired, and its `moveIns` carries the day's move-ins
  so far, so a loaded game's people, cars and crews carry on where they
  were and the evening's move-in report counts the whole day. A save from a
  game's first day also carries `periodMarks`, so that day's end bills the
  first maintenance and office rent as it would have unsaved. A save taken
  before 10:00 carries `morningVenueDay`, the day the shops' and fast
  food's day last closed, since theirs ends at 10:00 (a save without it
  counts today's as closed). A tower showing a once-only notice whose
  problem still stands (a waste or parking shortfall, a stranded floor, a
  cut-off metro platform, an elevator cut off from the lobby, a Modern
  waiting line jammed past an hour) carries `nudged`, the names of those
  notices (`cutOffShaft:<id>` for each such elevator,
  `longLine:<shaft>:<floor>` for each such line), so a reload does not show
  one again (a save without it shows each again while
  its problem stands). Every save carries `milestonesChecked: true`, which
  says its `milestones` list is the one the daily check keeps: the load keeps
  the list as it is, and a milestone met since the last check is granted and
  announced at the day's end, as the game that saved would. A save without
  it (from an older engine, or one a host edited and dropped it from)
  adopts every milestone already met, silently. The elevator
  panels' hourly figures start over on a load, unless a shaft is on Auto
  (`elevatorLoad`, below). A save from before the crowd
  was saved loads with nobody in the building, and the tower fills again
  from the lobby; one from before `waitsSeen` starts with no waits
  remembered; one from before `estimateSeats` counts a passenger car's whole
  load as the estimate's until the car empties. The `.TDT` format carries none of the four.
- **The loader repairs.** A damaged or hand-edited save is coerced the way the
  web game's loader does. It refuses a file it cannot read at all, and a save
  with no numeric `minutes` or no `units` list at its top level, which would
  otherwise load as an empty tower.
- **Newer saves are refused.** A save written by a newer engine than the one
  loading it is refused rather than half-read. `engineIdentity()` tells you
  which save version an engine writes. A save is version 7 unless it holds a
  lobby taller than one story, which makes it version 9 (one entry per hall).
  A version 8 save, which gave each floor one height, still loads. A save is
  version 10 when an elevator schedule holds back an hour the player cut back
  that a car sold since left at the whole fleet's size, so a car bought back
  does not join it. A save is version 11 when it folds a row of plain floor
  tiles into one entry: `{"id":43,"kind":"floor","floor":2,"x":167,"run":60}`
  stands for 60 tiles at x 167 to 226 with ids 43 to 102. Most built towers
  have such a row, and folding them about halves a large save. Read a save's
  units through the engine; a tool that reads the JSON itself unfolds each
  `run` in place. A save is version 12 when an elevator schedule has Auto on
  (`schedule.autoTune`, which every Modern elevator starts with): the engine
  re-tunes that shaft's car counts at 5 AM each game day from its measured
  traffic, and the save then carries `elevatorLoad`, the elevators' hourly
  load rings and each shaft's `hourStart` (its demand at the top of the
  hour under way, which the next hourly sample weighs against its own), so
  a reload re-tunes the same way. An older engine would drop
  the flag, so it refuses the save. A save is version 13 when a shaft keeps the
  settings block of the 1994 `.TDT` it came from (`tdtSchedule`, 112 hex
  digits): the simulation never reads it, and `exportTdt` writes it back, so
  a tower brought in from 1994 goes back out with its elevator settings.

## Versioning

The package version is the engine crate's version (`Cargo.toml`),
which is separate from the web game's version. Each engine release:

- publishes this package at that version;
- tags the repository `v<version>` and publishes a GitHub release with
  that version's changelog section and the zipped builds;
- adds a section to the [changelog](https://github.com/gumlark/verticopolis-engine/blob/main/CHANGELOG.md),
  written for people who build on the engine.

The version goes up when the engine's contract moves: the conformance lock
(simulation behavior), the save version, the frame or view layout, the
catalog, the identity record, the binding's declarations, or this package's
own exports (a new or changed TypeScript module, such as `port/commandLog`
in 1.69.0). A change that
keeps all of these, such as a speed-up, does not raise the version on its
own; it ships with the next release.

To pin exactly, depend on an exact version (`"1.76.1"`, not `"^1.76.1"`): see
[Stability](#stability).

## Stability

- **No semver promise yet.** Until the engine's compatibility policy is
  written ([#47](https://github.com/gumlark/verticopolis-engine/issues/47)), a
  minor version can change a call's shape or the game's behavior. Pin an
  exact version and read the changelog before you move.
- **The conformance lock is the contract.** Every change to the simulation
  lands with an updated
  [`conformance/expected.json`](https://github.com/gumlark/verticopolis-engine/tree/main/conformance),
  the recorded state hashes of a suite of scripted games. An engine at a
  given version replays that suite exactly.
- **The calls in the API reference change only on purpose,** with a
  changelog line. Everything else the binding exports is internal.

## Using the Rust crate instead

A Rust host (a native client, a server, a tool) can depend on the crate,
[`verticopolis-engine`](https://crates.io/crates/verticopolis-engine),
directly instead of on this package:

```sh
cargo add verticopolis-engine
```

The [Rust crate guide](https://github.com/gumlark/verticopolis-engine/blob/main/docs/engine-site/guides/crate.md)
has a Rust quick start, and
[`API.md`](https://github.com/gumlark/verticopolis-engine/blob/main/API.md)
is the full guide: the Rust calls, the conformance harness a host uses to
prove it runs the real simulation, and the build metadata.

## License

MIT. See [`LICENSE`](https://github.com/gumlark/verticopolis-engine/blob/main/LICENSE). The licenses of the Rust crates compiled
into the WebAssembly, and of fflate, whose deflate the engine ports, are in
`web/THIRD-PARTY.json`.
