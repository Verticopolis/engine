// The engine port's tower settings a host makes on the player's behalf: free
// building, random emergencies and, before hour zero, the starting balance
// (`src/wasm_port_life.rs`, `src/starting_balance.rs`). Part of `EnginePort`
// (`enginePort.ts`).
import type { PortRecord } from "./enginePort.ts";

/** A tower's settings and its setup before hour zero. */
export interface EnginePortSetup {
  /** Whether this is a free-build tower: every kind unlocked and funds that never run out. */
  creative(): boolean;
  /** Turns free building on or off; the record's own value is 1 when it is on. */
  setCreative(on: boolean): PortRecord;
  /** Whether the daily roll can start a fire or call in a bomb threat (always on in Classic). */
  emergencies(): boolean;
  /** Turns random fires and bomb threats on or off; refused where the catalog's
   *  `rules.emergenciesToggleable` is false. The record's own value is 1 when they are on. */
  setEmergencies(on: boolean): PortRecord;
  /** Whether no step of play has run since the tower was founded or loaded, so
   *  `setStartingBalance` still takes. The first step of play closes it. */
  beforeHourZero(): boolean;
  /** Sets the tower's funds before hour zero, to a whole number of the
   *  catalog's `rules.startingBalance.step` from its `min` to its `max`.
   *  Refused, changing nothing, once the clock has run, on a free-build tower,
   *  or off those bounds; the reason is `lastReason()`. Its own slot is
   *  `funds`, the funds after; the delta is the change to the funds, not a
   *  cost or income to announce. */
  setStartingBalance(amount: number): PortRecord;
}
