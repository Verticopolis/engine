---
crate: minor
---
- a per-tower switch for buried treasure: `Simulation::set_buried_treasure` and `Simulation::buried_treasure` (the new `buried_treasure` module), and the binding's `setBuriedTreasure(on)` and `buriedTreasure()`. On by default. Off, in either mode and at any time, a room built on fresh basement tiles never turns up treasure and no find is rolled, while the room still costs what it costs and the tiles still count as dug. The save writes `"buriedTreasure": false` while it is off and nothing while it is on, so every older save loads with it on and saves made with it on are unchanged.
- `EnginePort` gains `buriedTreasure` and `setBuriedTreasure` through `EnginePortSetup`; the view layout names the `setBuriedTreasure` record (`VIEW_LAYOUT_VERSION` 41). The conformance suite adds a `setBuriedTreasure` command and the `buried-treasure-off-classic` scenario; no other checkpoint moves.
