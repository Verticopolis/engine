/**
 * The starting balance's bounds in the catalog's `rules` block
 * (`src/catalog/rules.rs`, `StartingBalanceRule`): what the engine's
 * `setStartingBalance` accepts before hour zero. `CatalogRules` in
 * `catalogTypes.ts` extends it.
 */

/** The `CatalogRules` field a setup screen reads. */
export interface CatalogStartingBalanceRules {
  /** The same in both modes. */
  readonly startingBalance: CatalogStartingBalance;
}

/** What a starting balance may be: a whole number of `step` dollars from
 *  `min` to `max`. The engine refuses any other amount. */
export interface CatalogStartingBalance {
  /** The lowest starting balance, in dollars. */
  readonly min: number;
  /** The highest starting balance, in dollars. */
  readonly max: number;
  /** A starting balance is a whole number of these, in dollars. */
  readonly step: number;
}
