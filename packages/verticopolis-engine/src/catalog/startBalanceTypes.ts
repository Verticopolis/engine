/**
 * The starting balance's bounds in the catalog's `economy` block
 * (`src/catalog/rules.rs`, `StartBalanceRule`): what the engine's
 * `startBalance` takes before hour zero (#176). `CatalogEconomy` in
 * `catalogTypes.ts` extends it.
 */

/** The `CatalogEconomy` field a setup screen reads. */
export interface CatalogStartBalanceEconomy {
  /** The same in both modes. */
  readonly startBalance: CatalogStartBalance;
}

/** The range `startBalance` takes, both ends included, in multiples of `step`. */
export interface CatalogStartBalance {
  readonly min: number;
  readonly max: number;
  /** Every balance it takes is a multiple of this. */
  readonly step: number;
}
