---
crate: minor
---
- the catalog's `rules.elevatorSchedule` publishes the ranges the engine keeps
  an elevator schedule to: `waitingCarResponseMax` (in floors),
  `floorDepartureMax` and `floorDepartureDefault` (in seconds), the same in
  both modes, so a schedule window's controls stop where the engine clamps.
  `CatalogRules` extends `CatalogElevatorScheduleRules`
  (`catalog/elevatorScheduleTypes`), and `Rules::elevator_schedule` (an
  `ElevatorScheduleRule`) gives Rust hosts the same.
