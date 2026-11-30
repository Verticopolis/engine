---
crate: minor
---
- a per-tower switch for random fires and bomb threats (#160): `Simulation::set_emergencies` and `Simulation::emergencies`, and the binding's `setEmergencies(on)` and `emergencies()`. On by default. Off, the daily roll starts no fire and calls in no ransom, so no choice is ever pending. The roll is still drawn: a day whose roll starts no emergency plays as it would with the switch on, and a day whose roll would have goes on to the newspaper draw. The thief and Santa are unchanged, and a fire or bomb search already under way runs its course. Only Modern can turn them off: the catalog's new `rules.emergenciesToggleable` says so, and Classic refuses.
- the save writes `"emergencies": false` while the switch is off and nothing while it is on, so every older save loads with emergencies on and saves made with them on are unchanged.
- the conformance suite adds `emergencies-off-modern` and a `setEmergencies` scenario command; the catalog's shape moves to `CATALOG_VERSION` 27 for the new rule, so the catalog digests move, and no other checkpoint moves.
