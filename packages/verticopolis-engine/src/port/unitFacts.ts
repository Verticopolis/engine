import type { FacilityKind, VacateReason } from "../model/types.ts";
import type { EnginePort, PortRecord } from "./enginePort.ts";

/**
 * A room's problem facts, decoded from the port's `unitFacts` record: the
 * access and No Rate lines, a long walk, the lobby block, the main gripe,
 * why an empty room won't lease, a notice and the amenity helping the room.
 * The engine decides each one; a frontend only words them. The slots and code
 * tables come from the port's own `viewLayout()`, so a game imports no engine
 * at runtime.
 *
 * `unitFacts` runs the engine's congestion attribution, so a game reads it on
 * selection and on its card's refresh triggers, never per frame.
 */

/** How the lobby reaches the room, by the engine's access line. */
export type AccessLine = "notConnected" | "cutOff" | "reachable" | "noRoute";

/** Which No Rate line a room shows. */
export type NoRateLine = "occupied" | "offMarket";

/** The class that binds a floor's congestion reading. */
export type CongestionBinding = "elevator" | "stairs" | "escalator" | "walkways" | "none";

/** The passenger elevator stopping on the room's floor with the most room
 *  for cars, which the congestion advice names. */
export interface RoomyShaft {
  readonly kind: FacilityKind;
  readonly bottom: number;
  readonly top: number;
  readonly cars: number;
  readonly maxCars: number;
}

/** A gripe: what holds the room's satisfaction down most. */
export interface GripeFacts {
  readonly cause: VacateReason;
  /** What jams the floor, for a congestion gripe; null otherwise. */
  readonly binding: CongestionBinding | null;
  /** A passenger elevator stops on the floor. */
  readonly elevatorHere: boolean;
  /** A noisy neighbor sits beside the room. */
  readonly adjacent: boolean;
  /** A nightclub is within earshot. */
  readonly club: boolean;
  /** The share of the tower a service covers (0 to 1), or null. */
  readonly coverage: number | null;
  /** The room's floor is reachable from the lobby. */
  readonly floorReachable: boolean;
  /** The roomiest elevator here, for an elevator-bound congestion gripe;
   *  null when every one runs all its cars or the gripe is another. */
  readonly roomyShaft: RoomyShaft | null;
}

/** A room far from a lobby, and where a sky lobby would lift it. */
export interface LobbyFacts {
  /** Floors to the nearest lobby. */
  readonly distance: number;
  /** Satisfaction sinks toward notice, rather than only being capped. */
  readonly sinking: boolean;
  /** The floor a sky lobby would go on, or null with no closer slot. */
  readonly slotFloor: number | null;
  readonly onSlot: boolean;
  readonly needsSupport: boolean;
  readonly clearFirst: boolean;
}

/** An empty room that would not keep a new tenant. */
export interface WontLeaseFacts {
  /** What it costs a month to hold empty. */
  readonly carry: number;
  /** The gripe a tenant would leave over, or null when the engine names none. */
  readonly gripe: GripeFacts | null;
}

/** A tenant on notice. */
export interface NoticeFacts {
  readonly reason: VacateReason;
  readonly minutesLeft: number;
  /** Satisfaction now, and what keeps the tenant (both 0 to 1). */
  readonly satisfaction: number;
  readonly keepAt: number;
}

/** The amenity helping the room most. */
export interface AmenityFacts {
  readonly kind: FacilityKind;
  /** How far it lifts the room's ceiling, above 0 and up to 1. */
  readonly lift: number;
}

/** One room's problem facts; each part is null where it does not apply. */
export interface UnitFacts {
  readonly id: number;
  readonly kind: FacilityKind;
  readonly access: AccessLine | null;
  readonly noRate: NoRateLine | null;
  readonly farWalk: boolean;
  readonly lobby: LobbyFacts | null;
  readonly gripe: GripeFacts | null;
  readonly wontLease: WontLeaseFacts | null;
  readonly notice: NoticeFacts | null;
  readonly amenity: AmenityFacts | null;
}

/** The port members the reader asks. */
export type UnitFactsPort = Pick<EnginePort, "viewLayout" | "unitFacts">;

interface Layout {
  kinds: readonly string[];
  vacateReasons: readonly string[];
  accessLines: readonly string[];
  noRateLines: readonly string[];
  bindings: readonly string[];
  records: { unitFacts: readonly string[] };
}

/** `table[code]`, or null for an absent (NaN) or unknown code. */
function named<T extends string>(table: readonly string[], code: number): T | null {
  return Number.isSafeInteger(code) && code >= 0 && code < table.length ? (table[code] as T) : null;
}

/** Reads rooms' problem facts through the port, one record per call. */
export class UnitFactsReader {
  private readonly layout: Layout;
  private readonly at: Readonly<Record<string, number>>;
  private readonly port: UnitFactsPort;

  constructor(port: UnitFactsPort) {
    this.port = port;
    this.layout = JSON.parse(port.viewLayout()) as Layout;
    this.at = Object.fromEntries(this.layout.records.unitFacts.map((n, i) => [n, i]));
  }

  /** Room `id`'s facts, or undefined for an id that names no room. */
  read(id: number): UnitFacts | undefined {
    const r = this.port.unitFacts(id);
    const l = this.layout;
    if (r.length < l.records.unitFacts.length || this.slot(r, "id") !== id) return undefined;
    const kind = named<FacilityKind>(l.kinds, this.slot(r, "kindCode"));
    if (kind === null) return undefined;
    return {
      id,
      kind,
      access: named<AccessLine>(l.accessLines, this.slot(r, "access")),
      noRate: named<NoRateLine>(l.noRateLines, this.slot(r, "noRate")),
      farWalk: this.flag(r, "farWalk"),
      lobby: this.lobby(r),
      gripe: this.gripe(r, "gripe"),
      wontLease: this.flag(r, "wontLease")
        ? { carry: this.slot(r, "carry"), gripe: this.gripe(r, "leaseGripe") }
        : null,
      notice: this.notice(r),
      amenity: this.amenity(r),
    };
  }

  private slot(r: PortRecord, name: string): number {
    const i = this.at[name];
    return i === undefined ? NaN : r[i];
  }

  private flag(r: PortRecord, name: string): boolean {
    return this.slot(r, name) === 1;
  }

  private lobby(r: PortRecord): LobbyFacts | null {
    if (!this.flag(r, "lobby")) return null;
    return {
      distance: this.slot(r, "lobbyDistance"),
      sinking: this.flag(r, "sinking"),
      slotFloor: this.flag(r, "slot") ? this.slot(r, "slotFloor") : null,
      onSlot: this.flag(r, "onSlot"),
      needsSupport: this.flag(r, "needsSupport"),
      clearFirst: this.flag(r, "clearFirst"),
    };
  }

  private gripe(r: PortRecord, prefix: "gripe" | "leaseGripe"): GripeFacts | null {
    if (!this.flag(r, prefix)) return null;
    const l = this.layout;
    const cause = named<VacateReason>(l.vacateReasons, this.slot(r, `${prefix}Cause`));
    if (cause === null) return null;
    const coverage = this.slot(r, `${prefix}Coverage`);
    return {
      cause,
      binding: named<CongestionBinding>(l.bindings, this.slot(r, `${prefix}Binding`)),
      elevatorHere: this.flag(r, `${prefix}ElevatorHere`),
      adjacent: this.flag(r, `${prefix}Adjacent`),
      club: this.flag(r, `${prefix}Club`),
      coverage: Number.isFinite(coverage) ? coverage : null,
      floorReachable: this.flag(r, `${prefix}FloorReachable`),
      roomyShaft: this.roomyShaft(r, prefix),
    };
  }

  private roomyShaft(r: PortRecord, prefix: "gripe" | "leaseGripe"): RoomyShaft | null {
    const kind = named<FacilityKind>(this.layout.kinds, this.slot(r, `${prefix}ShaftKind`));
    if (kind === null) return null;
    const field = (name: string): number => this.slot(r, `${prefix}Shaft${name}`);
    return { kind, bottom: field("Bottom"), top: field("Top"), cars: field("Cars"), maxCars: field("MaxCars") };
  }

  private notice(r: PortRecord): NoticeFacts | null {
    if (!this.flag(r, "notice")) return null;
    const reason = named<VacateReason>(this.layout.vacateReasons, this.slot(r, "noticeReason"));
    if (reason === null) return null;
    return {
      reason,
      minutesLeft: this.slot(r, "minutesLeft"),
      satisfaction: this.slot(r, "noticeSatisfaction"),
      keepAt: this.slot(r, "keepAt"),
    };
  }

  private amenity(r: PortRecord): AmenityFacts | null {
    const kind = named<FacilityKind>(this.layout.kinds, this.slot(r, "amenity"));
    const lift = this.slot(r, "amenityLift");
    return kind !== null && lift > 0 ? { kind, lift } : null;
  }
}
