---
crate: minor
---
- `port/commandLog`: the recording port and the replay now agree on which
  `tick` times a log may hold (`tickMinutes`). A negative time, NaN, minus
  infinity or a missing argument, which the engine runs as no step (it still
  refills a creative tower's funds), is recorded and replays as the same
  call, counting 0 minutes; an endless time
  or one that is not a number is refused by the recording port before the
  log or the engine sees it, as the replay refuses it. A log that recorded a
  negative or NaN `tick` in 1.69.0 now replays.
- `replayCommandLog` plays the values `parseCommandLog` checked, read once,
  and `parseCommandLog` answers a frozen copy of them, so a log whose values
  change between reads cannot pass the check with one call and play another.
  `log()` snapshots no longer share objects a caller could edit.
- The 1.69.0 entry said a log names the engine build that wrote it. It names
  the engine version and the contracts `engineIdentity()` lists (no build
  hash), and the typed arrays it keeps are `Float64Array` and `Uint8Array`.
