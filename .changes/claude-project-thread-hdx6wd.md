---
crate: minor
---
- `ruleset::Ruleset`: extension points for rules a crate adds on top of the
  engine, called before and after the moves, the hourly work and the daily
  work of each step, in an order the module documents.
  `Simulation::set_ruleset` installs one and `Simulation::ruleset_mut`
  reads it; `Ruleset::as_any_mut` lets the crate that installed it read
  its own type back. The engine installs none, so nothing changes for a game that
  sets none: no new random draw, no new saved key, the same conformance lock.
- `Engine::simulation` and `Engine::simulation_mut` give a crate that builds
  its own WebAssembly module on the binding, with exports of its own, the
  game an `Engine` runs.
