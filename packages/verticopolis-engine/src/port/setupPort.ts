// The engine port's setup commands (#176, `src/wasm_port_setup.rs`): what a
// host sets on a tower once it is founded or loaded and before its first step
// of play, refused once the clock has run, and the tower's star unlocks. Part of
// `EnginePort` (`enginePort.ts`).
import type { PortRecord } from "./enginePort.ts";

/** Setup before hour zero. */
export interface EnginePortSetup {
  /** Starts the tower with `amount` in funds: a multiple of the step within
   *  the catalog's `economy.startBalance`. Refused, changing nothing, once a
   *  step of play has run since the tower was founded or loaded, while free
   *  building is on, or outside the bounds. The record's own value is the
   *  balance after (the balance as it stands when refused). */
  startBalance(amount: number): PortRecord;
  /** Sets the tower's star rating, from 1 to 5, as a tower saved at that
   *  rating opens: from four stars it has had its favorable VIP visit. Refused,
   *  changing nothing, once a step of play has run since the tower was founded
   *  or loaded, outside the range, or below the tower's own rating. The
   *  record's own value is the rating after (the rating as it stands when
   *  refused). */
  startStar(star: number): PortRecord;
  /** Whether the setup window is open: no step of play has run since the tower
   *  was founded or loaded, so `startBalance` is still taken. */
  beforeHourZero(): boolean;
  /** Whether a kind waits for its star rating (`min_star`) before it may be
   *  built, and the Sky Bridge for its star bar. On unless a host turned them
   *  off; a free-build tower has none either way. */
  starUnlocks(): boolean;
  /** Turns the star unlocks on or off, at any time and in either mode. Off,
   *  every kind the mode offers may be built from the start while the funds
   *  stay real; the stars still count for everything else. The save keeps the
   *  setting. The record's own value is 1 when they are on. */
  setStarUnlocks(on: boolean): PortRecord;
  /** Whether digging out a basement tile nobody dug before can turn up buried
   *  treasure. On unless a host turned it off. */
  buriedTreasure(): boolean;
  /** Turns buried treasure on or off, at any time and in either mode. Off, a
   *  fresh basement tile finds nothing and the build draws nothing for it;
   *  the tiles still count as dug. The save keeps the setting. The record's
   *  own value is 1 when it is on. */
  setBuriedTreasure(on: boolean): PortRecord;
}
