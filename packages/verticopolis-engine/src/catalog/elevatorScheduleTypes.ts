/**
 * The elevator schedule's ranges in the catalog's `rules` block
 * (`src/catalog/rules.rs`, `ElevatorScheduleRule`): what the engine clamps a
 * schedule's waiting car response and floor departure to, and the departure
 * a car keeps with none set. `CatalogRules` in `catalogTypes.ts` extends it.
 */

/** The `CatalogRules` field a schedule window reads. */
export interface CatalogElevatorScheduleRules {
  /** The same in both modes. */
  readonly elevatorSchedule: CatalogElevatorSchedule;
}

/** What an elevator schedule may set. */
export interface CatalogElevatorSchedule {
  /** The most floors closer to a call an idle car must be than the assigned
   *  car before it answers (Waiting Car Response). */
  readonly waitingCarResponseMax: number;
  /** The longest a car holds at a served floor before it departs, in seconds
   *  (Standard Floor Departure). */
  readonly floorDepartureMax: number;
  /** How long a car holds at a served floor when its schedule sets no
   *  departure, in seconds. */
  readonly floorDepartureDefault: number;
}
