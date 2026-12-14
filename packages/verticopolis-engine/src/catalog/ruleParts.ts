/**
 * The parts of the catalog's `rules` block that keep their types in files of
 * their own. `CatalogRules` in `catalogTypes.ts` extends them all.
 */
import type { CatalogElevatorScheduleRules } from "./elevatorScheduleTypes.ts";
import type { CatalogSkyBridgeRules } from "./skyBridgeTypes.ts";
import type { CatalogStarDutyRules } from "./starDutyTypes.ts";
import type { CatalogStartingBalanceRules } from "./startingBalanceTypes.ts";

/** Every `CatalogRules` field kept in its own file. */
export interface CatalogRuleParts
  extends CatalogStarDutyRules, CatalogSkyBridgeRules, CatalogElevatorScheduleRules, CatalogStartingBalanceRules {}
