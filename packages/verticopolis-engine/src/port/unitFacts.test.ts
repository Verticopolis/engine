import { describe, expect, it, vi } from "vitest";
import { UnitFactsReader } from "./unitFacts.ts";
import { recyclingCardOf } from "./recyclingPort.ts";
import { LAYOUT, code, mockPort, record } from "../testing/mockPort.ts";

/**
 * The room-facts decoder over a mock port: records encoded from the engine's
 * layout fixture, decoded into named facts. What the facts say about a real
 * tower is held by the Rust diagnostics tests.
 */

/** `name`'s code in one of the report tables the mock's `code` does not list. */
function reportCode(table: "accessLines" | "noRateLines" | "bindings", name: string): number {
  const values = (LAYOUT as unknown as Record<string, string[]>)[table];
  const at = values.indexOf(name);
  if (at < 0) throw new Error(`${table} has no ${name}`);
  return at;
}

/** Every slot NaN, as the engine sends an absent section, then `fields`. */
function facts(fields: Record<string, number>): Float64Array {
  const blank = Object.fromEntries(LAYOUT.records.unitFacts.map((n) => [n, NaN]));
  return record("unitFacts", { ...blank, ...fields });
}

const QUIET = { id: 7, kindCode: code("kinds", "office"), farWalk: 0, lobby: 0, gripe: 0, wontLease: 0, notice: 0 };

function reader(answer: Float64Array) {
  const port = mockPort(vi, { unitFacts: () => answer });
  return { port, facts: new UnitFactsReader(port) };
}

describe("UnitFactsReader", () => {
  it("decodes a room with no problems as all null and asks the port once", () => {
    const { port, facts: r } = reader(facts({ ...QUIET, access: reportCode("accessLines", "reachable") }));
    expect(r.read(7)).toEqual({
      id: 7,
      kind: "office",
      access: "reachable",
      noRate: null,
      farWalk: false,
      lobby: null,
      gripe: null,
      wontLease: null,
      notice: null,
      amenity: null,
    });
    expect(vi.mocked(port.unitFacts).mock.calls).toEqual([[7]]);
  });

  it("decodes the access, No Rate and long-walk lines", () => {
    const { facts: r } = reader(
      facts({
        ...QUIET,
        access: reportCode("accessLines", "cutOff"),
        noRate: reportCode("noRateLines", "offMarket"),
        farWalk: 1,
      }),
    );
    expect(r.read(7)).toMatchObject({ access: "cutOff", noRate: "offMarket", farWalk: true });
  });

  it("decodes the lobby block, with and without a sky lobby slot", () => {
    const withSlot = reader(
      facts({
        ...QUIET,
        lobby: 1,
        lobbyDistance: 14,
        sinking: 1,
        slot: 1,
        slotFloor: 15,
        onSlot: 0,
        needsSupport: 1,
        clearFirst: 0,
      }),
    ).facts.read(7);
    expect(withSlot?.lobby).toEqual({
      distance: 14,
      sinking: true,
      slotFloor: 15,
      onSlot: false,
      needsSupport: true,
      clearFirst: false,
    });
    const noSlot = reader(
      facts({ ...QUIET, lobby: 1, lobbyDistance: 20, sinking: 0, slot: 0, slotFloor: 3 }),
    ).facts.read(7);
    expect(noSlot?.lobby).toMatchObject({ distance: 20, sinking: false, slotFloor: null });
  });

  it("decodes a congestion gripe with the roomiest elevator", () => {
    const { facts: r } = reader(
      facts({
        ...QUIET,
        gripe: 1,
        gripeCause: code("vacateReasons", "congestion"),
        gripeBinding: reportCode("bindings", "elevator"),
        gripeElevatorHere: 1,
        gripeAdjacent: NaN,
        gripeClub: NaN,
        gripeCoverage: NaN,
        gripeFloorReachable: NaN,
        gripeShaftKind: code("kinds", "elevatorStandard"),
        gripeShaftBottom: 1,
        gripeShaftTop: 12,
        gripeShaftCars: 2,
        gripeShaftMaxCars: 8,
      }),
    );
    expect(r.read(7)?.gripe).toEqual({
      cause: "congestion",
      binding: "elevator",
      elevatorHere: true,
      adjacent: false,
      club: false,
      coverage: null,
      floorReachable: false,
      roomyShaft: { kind: "elevatorStandard", bottom: 1, top: 12, cars: 2, maxCars: 8 },
    });
  });

  it("keeps a coverage of 0, which the shops line reads apart from none", () => {
    const { facts: r } = reader(
      facts({
        ...QUIET,
        gripe: 1,
        gripeCause: code("vacateReasons", "unmetDemand"),
        gripeCoverage: 0,
        gripeFloorReachable: 1,
      }),
    );
    expect(r.read(7)?.gripe).toMatchObject({
      cause: "unmetDemand",
      coverage: 0,
      floorReachable: true,
      roomyShaft: null,
    });
  });

  it("drops a gripe whose cause the layout does not name", () => {
    const { facts: r } = reader(facts({ ...QUIET, gripe: 1, gripeCause: 999 }));
    expect(r.read(7)?.gripe).toBeNull();
  });

  it("decodes a room that won't lease, with and without its gripe", () => {
    const held = reader(
      facts({
        ...QUIET,
        wontLease: 1,
        carry: 4_500,
        leaseGripe: 1,
        leaseGripeCause: code("vacateReasons", "noise"),
        leaseGripeAdjacent: 1,
        leaseGripeClub: 0,
      }),
    ).facts.read(7);
    expect(held?.wontLease).toEqual({
      carry: 4_500,
      gripe: {
        cause: "noise",
        binding: null,
        elevatorHere: false,
        adjacent: true,
        club: false,
        coverage: null,
        floorReachable: false,
        roomyShaft: null,
      },
    });
    const bare = reader(facts({ ...QUIET, wontLease: 1, carry: 0, leaseGripe: 0 })).facts.read(7);
    expect(bare?.wontLease).toEqual({ carry: 0, gripe: null });
  });

  it("decodes a notice, and none when its reason is unknown", () => {
    const on = reader(
      facts({
        ...QUIET,
        notice: 1,
        noticeReason: code("vacateReasons", "rent"),
        minutesLeft: 300,
        noticeSatisfaction: 0.31,
        keepAt: 0.5,
      }),
    ).facts.read(7);
    expect(on?.notice).toEqual({ reason: "rent", minutesLeft: 300, satisfaction: 0.31, keepAt: 0.5 });
    expect(reader(facts({ ...QUIET, notice: 1, noticeReason: NaN })).facts.read(7)?.notice).toBeNull();
  });

  it("decodes the amenity only when it lifts the room", () => {
    const lifted = reader(facts({ ...QUIET, amenity: code("kinds", "fastFood"), amenityLift: 0.2 })).facts.read(7);
    expect(lifted?.amenity).toEqual({ kind: "fastFood", lift: 0.2 });
    const flat = reader(facts({ ...QUIET, amenity: code("kinds", "fastFood"), amenityLift: 0 })).facts.read(7);
    expect(flat?.amenity).toBeNull();
  });

  it("answers undefined for a short record, one about another room, or an unknown kind", () => {
    expect(reader(new Float64Array(0)).facts.read(7)).toBeUndefined();
    expect(reader(facts({ ...QUIET, id: 8 })).facts.read(7)).toBeUndefined();
    expect(reader(facts({ ...QUIET, kindCode: 9_999 })).facts.read(7)).toBeUndefined();
  });
});

describe("recyclingCardOf", () => {
  it("names the card's four numbers", () => {
    expect(recyclingCardOf([1_200, 1_000, 0.42, 0])).toEqual({
      population: 1_200,
      capacity: 1_000,
      fill: 0.42,
      demandMet: false,
    });
    expect(recyclingCardOf([800, 1_000, 0.1, 1]).demandMet).toBe(true);
  });
});
