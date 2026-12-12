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
  `maxCalls`. A log without host calls reads as before (format 1).
