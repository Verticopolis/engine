---
crate: minor
---
- `Simulation::call_in_ransom` (port command `callInRansom`, record slot
  `cost`) calls in the ransom the daily roll calls in at four stars and up,
  on the day a host picks: the same pending choice, price and log line,
  answered with `resolve_choice`. It takes no money and draws nothing from
  the random stream. `RansomRefusal` names why not: `pending`, `stars`,
  `off`, `searching` or `security`. `events::RANSOM` is the ransom. View
  layout version 37.
