/**
 * A Modern theater's films, Auto-rebook choices and ticket prices in the
 * catalog's `economy` block (#1950), split out of `catalogTypes.ts`, which
 * re-exports them.
 */
import type { FilmPolicy, FilmTier, TicketPrice } from "../port/commands.ts";

/** A film a theater can show, as the catalog publishes it (#1950). */
export interface CatalogFilm {
  readonly key: FilmTier;
  /** What the card calls it ("New film", "Feature", ...). */
  readonly label: string;
  /** What showing it costs, charged once. */
  readonly price: number;
}

/** An Auto-rebook choice for a Modern theater (#1950): the policy the save
 *  stores, and the film it books again once the theater's film is spent, or
 *  null where rebooking is off. */
export interface CatalogFilmRebook {
  readonly policy: FilmPolicy;
  readonly film: FilmTier | null;
}

/** A ticket price step for a Modern theater (#1950): what it multiplies a
 *  seat's ticket income by, and the share of the crowd's visits the theater
 *  draws, both against Normal's 1. */
export interface CatalogTicketPrice {
  readonly key: TicketPrice;
  /** What the card calls it ("Low", "Normal", ...). */
  readonly label: string;
  readonly incomeMult: number;
  readonly pickMult: number;
}
