// The engine port's setup commands (#176, `src/wasm_port_setup.rs`): what a
// host sets on a tower once it is founded or loaded and before its first step
// of play, refused once the clock has run. Part of `EnginePort`
// (`enginePort.ts`).
import type { PortRecord } from "./enginePort.ts";

/** Setup before hour zero. */
export interface EnginePortSetup {
  /** Starts the tower with `amount` in funds: a multiple of the step within
   *  the catalog's `economy.startBalance`. Refused, changing nothing, once a
   *  step of play has run since the tower was founded or loaded, while free
   *  building is on, or outside the bounds. The record's own value is the
   *  balance after (the balance as it stands when refused). */
  startBalance(amount: number): PortRecord;
  /** Whether the setup window is open: no step of play has run since the tower
   *  was founded or loaded, so `startBalance` is still taken. */
  beforeHourZero(): boolean;
}
