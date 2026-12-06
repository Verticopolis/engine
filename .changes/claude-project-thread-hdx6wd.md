---
crate: minor
---
- `Simulation::close_room`, `reopen_room` and `is_room_closed` close a
  standing room for a while and reopen it. A closed room keeps its tenant,
  but earns nothing, holds and draws nobody, drops out of the population
  and the star counts, takes no move-in and no hotel guest, pays no rent or
  condo tax, can't catch fire, and is left out of the hourly satisfaction
  pass, so its tenant neither sours nor leaves; a hotel room's guests leave
  unpaid when it closes. A closed room's state is the new
  `UnitState::Closed`, and `Extras::reopens_as` holds the state it reopens
  to, so every rule that asks the state finds it out of use at no extra
  cost. A match on `UnitState` with no wildcard needs a `Closed` arm.
  `Unit::shown_state` gives the state apart from a closure. The engine never
  closes a room itself, so a game that never calls it plays exactly as
  before.
- A frame carries unit state code 10, `closed`, and the panels name the
  state `closed`: the TypeScript `UnitState` gains `"closed"`, and
  `isOperational`, `isPresent`, `isTenanted` and `isDormant` read it as the
  engine does. `FRAME_LAYOUT_VERSION` is 2 (the state code table grew; no
  slot moved) and `VIEW_LAYOUT_VERSION` is 36 (the layout's `unitStates`
  appends `closed`).
- A closed room's save entry names the state it reopens to and adds
  `closed: true`, so an engine that does not know the closure reads the
  room open, and a save with no closed room is unchanged.
