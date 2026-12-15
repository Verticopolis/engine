---
crate: minor
---
- The stats strip (`statsStrip`, `tower_stats`) adds `occupiedTwinRooms` and
  `occupiedSuites`: the let rooms of `occupiedHotel` that are Twin Rooms and
  Suites (the rest are Single Rooms), so a host can count let hotel rooms by
  size. `VIEW_LAYOUT_VERSION` is 40; every other slot keeps its place.
