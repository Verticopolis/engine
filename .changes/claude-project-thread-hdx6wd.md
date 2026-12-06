---
crate: minor
---
- `Simulation::close_room`, `reopen_room` and `is_room_closed` close a
  standing room for a while and reopen it. A closed room keeps its tenant,
  but earns nothing, holds and draws nobody, drops out of the population,
  takes no move-in and no hotel guest, and is left out of the hourly
  satisfaction pass, so its tenant neither sours nor leaves; a hotel room's
  guests leave unpaid when it closes. `Unit::is_operational`, `is_present`,
  `is_tenanted` and `is_dormant` all read the closure. The engine never
  closes a room itself, so a game that never calls it plays exactly as
  before. A closed room's save entry carries `closed: true`.
