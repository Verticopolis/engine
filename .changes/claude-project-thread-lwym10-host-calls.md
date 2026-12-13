---
crate: minor
---
- The command log records and replays a frontend's own calls: pass
  `{ hostCalls }` (names mapped to `(engine, ...args) => unknown`) to
  `recordNewGame`, and its recording's `host.<name>(...args)` writes
  `["host:<name>", args]` before running the call with the real engine.
  `parseCommandLog` and `replayCommandLog` take the same option, replay a
  `host:` entry through the replay's own call in order with the port's, and
  refuse a log naming one they were not given. Host calls count toward
  `maxCalls` as one call each; a host call bounds any game time it runs
  itself, checks its arguments as untrusted, answers a refusal instead of
  throwing, and runs to its end (an async one is refused, and one that
  answers a promise throws; `docs/engine.md`, "Host calls"). A log without host calls
  reads as before (format 1).
