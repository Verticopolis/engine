---
crate: minor
---
- `port/commandLog` records a game played through the `EnginePort` and
  replays it: `recordNewGame(module, seed, mode)` hands back a port that
  logs every call that changes the game (reads are left out) and a `log()`
  snapshot; `replayCommandLog(module, log, limits)` founds the same game,
  plays the calls in order and answers the engine with its `stateDigest()`
  and `crowdDigest()`. A log from an untrusted source plays only inside the
  caller's limits on calls and game minutes, and a `tick` of endless or
  negative time is refused before anything runs. A log is
  plain JSON (format 1) that keeps every argument exactly, NaN, -0 and typed
  arrays included, and names the engine build that wrote it, so a replay on
  another build is refused. Nothing records unless a frontend asks for it;
  the simulation itself is unchanged.
