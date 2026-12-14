// The service inspector's keyed facts (`serviceDiagnostics`), split out of
// `enginePort.ts`, which re-exports them.

/** Low-frequency keyed inspector facts. Rust produces the status verdicts
 * and the numbers; neither the UI nor the binding recomputes game rules. */
export interface ServiceDiagnosticFacts {
  readonly hotel: {
    readonly rating: "notApplicable" | "counts" | "excluded";
    readonly condition: "other" | "dirty" | "infested";
    readonly infestDays: number | null;
    readonly recovery: boolean | null;
  };
  readonly parking: {
    readonly status: "notApplicable" | "ramp" | "connected" | "disconnected";
    readonly shortage: boolean | null;
    readonly have: number | null;
    readonly total: number | null;
    readonly offices: number | null;
    readonly suites: number | null;
  };
  readonly housekeeping: {
    readonly status: "notApplicable" | "adequate" | "nominalShortfall" | "observedShortfall";
    readonly crews: number | null;
    readonly maids: number | null;
    readonly rooms: number | null;
    readonly maidsPerUnit: number | null;
    readonly roomsPerMaid: number | null;
    readonly cleaned: number | null;
    readonly leftover: number | null;
    readonly infested: number | null;
    readonly outOfReach: number | null;
    readonly hasInfested: boolean | null;
    readonly hasOutOfReach: boolean | null;
    readonly recovery: boolean | null;
  };
  readonly retail: {
    readonly active: boolean;
    readonly today: number | null;
    readonly barWidth: number | null;
    readonly tier: "notApplicable" | "noData" | "low" | "average" | "booming";
    readonly localDemandPct: number | null;
    readonly advice: "none" | "underServed" | "overBuilt";
    readonly profitYest: number | null;
    readonly rainy: boolean | null;
  };
  readonly commercial: {
    /** More than two floors from a (sky) lobby, which halves a venue's trade;
     *  null for a unit the penalty never applies to (a sky bar, or a venue that
     *  earns no traffic income in this mode). */
    readonly lobbyFar: boolean | null;
  };
}
