# Hot-Path Review: Walk-ins and Shaft Summary

Reviewed revision: `e7860d0f13d1eeaefb80558a962613b4aa581e17` plus all changes in this worktree.

Scope: 22 tracked files (405 additions, 33 deletions) and three untracked documents. Changed hot-path code is under 1,000 lines, so no function appendix is required. Estimates below are upper bounds, not measurements.

| Item | Result | What was checked | Findings and resolution |
|---|---|---|---|
| HP-1 | clear | Traced `adopt_saved_crowd` through `load::assemble` (load); `start_walk_ins` through `spawn_step` and `move_people_and_cars` to `advance_step_inner` (per step); `walk_in_lobby_mult` through `collect_traffic_income` and `on_hour` (per hour); and `shaft_stop_summary` through `transport_detail` / `shaft_card`, WASM exports, `Cards.shaft`, and the web inspector (panel query). | Per-floor caches bound lobby-distance work; saved-booking and stop-summary fixes are in place. |
| HP-2 | clear | Compared per-venue lobby-distance lookup with R=2,900 and F<=110; traced the summary floor scan and card-row scan; checked `transport_detail` floor iteration against lobby-floor membership lookup. | Lobby membership uses binary search; summary and rows share stops. |
| HP-3 | clear | Checked `Transport::stop_floors` allocations in `shaft_stop_summary`, `transport_detail`, and `shaft_card`; reviewed the load-only maps in `adopt_saved_crowd`. | The memoized stop result is shared; restore maps use `FastMap`. |
| HP-4 | clear | Checked `Crowd::restore`, `sort_walk_ins`, and the changed retain path. The clamp preserves booking order; no repeated or edit-invariant sort was added. | None. |
| HP-5 | clear | Checked `limits`, `kept`, lobby-multiplier caches, and the hourly reach cache in `collect_traffic_income`. | Integer-keyed caches use `FastMap`; each pass-local lobby cache is bounded by floors visited. |
| HP-6 | clear | Checked `get_transport`, `room_units`, and unit-ID map lookups in the booking clamp. No linear ID search was added. | None. |
| HP-7 | clear | Compared the lobby-distance expression in `collect_traffic_income` with its earlier inline behavior, then traced the new load-time caller. | Both passes reuse floor multipliers without changing the calculation. |
| HP-8 | clear | Checked `Tower::census`, `room_index`, `lobby_reach`, `Tower::stops_of`, and the host's `Cards.shaft` cache. The walk-in limit is keyed by revision/weekend; the shaft summary uses the revision-keyed stops memo. | Existing cache keys and invalidation are preserved. |
| HP-9 | clear | Evaluated remedies against existing room, lobby-distance, and stops indexes, and the no-iteration `FastMap`. | All five first-round hot-path findings are patched. |
| HP-10 | clear | Checked `walk_in_limit`'s `(tower.revision, weekend)` key, `Tower::census`'s revision/unit-count key, fresh-crowd creation on load, booking-order preservation, and card-cache invalidation. | Weekend and load-reset tests exercise cache invalidation; restore rejects timestamps outside the current hour. |
| HP-11 | clear | Checked layout version, `SHAFT_CARD` slots, `stopPolicies`, and TypeScript decoding. Two scalar fields cross on shaft-card queries; no frame payload or build settings changed. | None. |
| HP-12 | clear | Checked the direct JSON `transport_detail` loop and the web caller path. The web caller uses `Cards.shaft` and its generation/revision/hour memo; `transportDetail` remains an inspector/editor query entry point. | JSON detail uses indexed lobby membership; shaft cards remain memoized. |

## Review resolutions

- Per-floor lobby-distance caches replace repeated lobby-list scans during save restore and hourly traffic. The hourly cache uses `FastMap`; the walk-in cap still keeps the 4,000-person absolute ceiling.
- Shaft summary and rendered stop rows share one revision-keyed `Tower::stops_of` result. JSON transport detail uses binary search over ordered lobby floors.
- Weekend transitions, cache reset after loading, and current-hour timestamp bounds are covered by focused tests. Restore skips non-finite timestamps and shares before counting.
- Integer-keyed restore and hourly caches use the existing `FastMap`; no new per-step allocation or scan was introduced.
- No benchmark was run. Counts above are upper-bound estimates, not measured timings.

## Validation

- `cargo fmt --all -- --check` and `cargo clippy --locked --all-targets -- -D warnings` passed.
- The Rust run passed 2,386 unit tests plus API and fixed-step integration tests after filtering one Windows CRLF-sensitive source-scanning test. It then hit the existing independence scanner's CRLF-sensitive match for the approved WASM `JSON.parse` import.
- Conformance lock regeneration and the subsequent referee passed; all scenarios and catalogs matched without snapshot drift.
- The consumer passed 11 tests. WASM generation and layer typechecking passed; the focused shaft-card WASM panel scenario passed.
- The full glue suite passed 425 tests; three long-running integration cases timed out. Package layer tests passed 469 tests with 3 skipped.
