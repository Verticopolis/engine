---
title: "Walk-in limits and shaft stop summaries"
type: "bugfix"
created: "2026-12-24"
status: "in-review"
baseline_commit: "e7860d0f13d1eeaefb80558a962613b4aa581e17"
context: []
---

<frozen-after-approval reason="user-directed work">

## Intent

**Problem:** Classic walk-ins have an oversized live-person ceiling, old saves can restore more pending arrivals per venue than the day's visitor count allows, and shaft cards omit the engine-owned stop policy and skipped-stop count.

**Approach:** Bound walk-in starts using the venues' daily visitor shares with conservative headroom, clamp restored Classic bookings per venue to the same hourly share used by traffic, and add an engine-derived stop policy and skipped-stop summary to shaft-card data.

## Boundaries & Constraints

**Always:** Preserve ordinary play, existing save compatibility, Classic/Modern stop rules, and the engine's single-source-of-truth boundary. Keep Rust tests focused on observed behavior and retain the current absolute walk-in safety ceiling.

**Ask First:** None. The requested scope is fixed.

**Never:** Do not implement issue #176's separate painted-room setup commands, change setup APIs, or alter unrelated simulation rules.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Walk-in ceiling | Classic tower with a small number of eligible venues and excessive due bookings | Starts are limited by the sum of daily-derived hourly shares with headroom, never above the absolute ceiling | Excess due bookings are discarded |
| Old save | Classic save with more pending bookings for one venue than its hourly share permits | Keep no more than that venue's rounded-up hourly share; preserve chronological order | Malformed entries continue to be skipped |
| Shaft stop summary | Standard, Classic express, and Modern express shafts with selected stops disabled | Card reports the policy and number of policy stops skipped according to the engine's mode rule | Non-elevators report null summary fields and zero stop rows |

</frozen-after-approval>

## Code Map

- `src/crowd/walk_ins.rs` -- walk-in ceiling and due-arrival start logic.
- `src/economy/traffic.rs` -- the hourly share used when venues book walk-ins.
- `src/crowd/adopt.rs` and `src/crowd/save_tests.rs` -- restore saved bookings and exercise the old-save case.
- `src/panels/elevators.rs` -- engine-owned transport detail.
- `src/wasm_port_panels.rs` and `src/wasm_port_panels_tests.rs` -- flat shaft-card contract.
- `packages/verticopolis-engine/src/port/cards.ts`, `panels.ts`, and `cards.test.ts` -- decode and type shaft-card summaries.
- `packages/verticopolis-engine/src/fixtures/viewLayout.json` -- checked-in view-layout fixture.
- `src/setup.rs` and `src/setup_tests.rs` -- existing #176 setup support, for inspection only.

## Tasks & Acceptance

**Execution:**
- [x] `src/crowd/walk_ins.rs` and `src/rule_tests/walk_ins.rs` -- derive the live cap from eligible venues' hourly visitor shares with headroom and test the ceiling -- reduce work in crowded Classic steps without changing normal arrivals.
- [x] `src/economy/traffic.rs`, `src/crowd/adopt.rs`, and `src/crowd/save_tests.rs` -- share the traffic hourly limit with Classic crowd restoration and test oversized legacy bookings -- prevent an old save from exceeding its venue's daily visitor allowance.
- [x] `src/panels/elevators.rs`, `src/wasm_port_panels.rs`, package shaft-card types/decoder/tests, and view-layout fixture -- publish and decode the stop policy and skipped-stop count -- frontends consume engine facts rather than re-derive express rules.
- [x] `.changes/maniator-engine-walk-ins-and-shafts.md` -- record the shipped patch tier -- satisfy the engine change-note convention.

**Acceptance Criteria:**
- Given a Classic tower with bounded walk-in venues, when excessive arrivals become due, then only the daily-derived hourly allowance plus documented headroom may be started.
- Given a Classic save with oversized per-venue bookings, when the crowd is restored, then each venue's pending count is at most the rounded-up hourly share used by traffic.
- Given an elevator shaft in either mode, when its card is read, then the policy and skipped-stop count reflect the engine's actual mode rule; stairs and escalators carry no stop summary.
- Given setup commands before hour zero, when issue #176 is inspected, then the report distinguishes the existing balance support from the still-missing painted-room setup capability without expanding this implementation.

## Verification

**Passed:**
- `cargo fmt --all -- --check`.
- `cargo clippy --locked --all-targets -- -D warnings`.
- Focused Rust `walk_ins`, `shaft`, restored-booking, and identity compatibility tests.
- 2,386 Rust unit tests, plus the API and fixed-step integration tests, with the Windows source-scanning attendance test filtered out.
- `cargo run --release --features conformance --bin conformance -- --update`; the referee then passed all scenarios and catalogs. Regeneration found no conformance snapshot changes.
- `(cd consumer && cargo test --locked)` -- 11 passed.
- `npm run wasm:build`, `npm run typecheck`, `npm run layer:typecheck`, `npm run lint`, `npm test` (31 tools tests and 27 scripts tests), `npm run layer:test` (469 passed, 3 skipped), and the focused WASM panel getter scenario.
- Targeted `npx prettier --check` for every changed TypeScript/JSON package file.

**Environment-limited:**
- The full Rust test run in this Windows worktree hits two existing CRLF-sensitive source-scanning tests: the attendance test expects LF-only delimiters, and the independence scanner misses the already-approved `JSON.parse` import when matching raw CRLF source. The filtered run passed 2,386 unit tests but exited on the latter scanner.
- `npm run glue:test` passed 425 tests; three long-running integration cases timed out (two conformance answer-choice replays and one split-tower diagnostics scenario).
- Repository-wide `npm run format:check` reports 217 files. The changed TypeScript/JSON package files pass the targeted Prettier check.

### Review Findings

- [x] [Review][Patch] Reject saved walk-in bookings beyond the current hour [src/crowd/adopt.rs:31-38]
- [x] [Review][Patch] Reject non-finite restored timestamps and hourly shares [src/crowd/adopt.rs:39-52]
- [x] [Review][Patch] Cache lobby multipliers by floor during hourly and restore passes [src/economy/traffic.rs:98-103, src/crowd/adopt.rs:21-27]
- [x] [Review][Patch] Share memoized shaft stops between summary and row generation [src/panels/elevators.rs:52-69, src/wasm_port_panels.rs:202-244]
- [x] [Review][Patch] Use indexed lobby membership in transport detail [src/panels/elevators.rs:145-153]
- [x] [Review][Patch] Test walk-in limit invalidation on weekend and load [src/rule_tests/walk_ins.rs, src/crowd/save_tests.rs]
- [x] [Review][Patch] Use fast integer-key maps for saved-booking limits [src/crowd/adopt.rs:21-35]
- [x] [Review][Patch] Use `FastMap` for the hourly per-floor lobby multiplier cache [src/economy/traffic.rs]
