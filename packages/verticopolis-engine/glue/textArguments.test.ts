import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { WasmEngine } from "../src/binding/binding.ts";
import { conformanceFile } from "./paths.ts";
import { wasm } from "./wasmEngine.ts";

/**
 * A text argument that is not a string (#192): the glue refuses it with a
 * `TypeError` before it reaches the module's memory, where it used to trap
 * the instance with "memory access out of bounds". The instance it was sent
 * to stays whole: it plays on exactly as a twin that never saw the call.
 */

const TOWER = readFileSync(conformanceFile("conformance/fixtures/towerone-star4.vctower"), "utf8");

function tower(): WasmEngine {
  return wasm().Engine.fromVctower(TOWER, null);
}

/** The first office in the tower's save. */
function anOffice(engine: WasmEngine): number {
  const units = (JSON.parse(engine.serialize()) as { units: { id: number; kind: string }[] }).units;
  const office = units.find((u) => u.kind === "office");
  if (!office) throw new Error("the fixture has no office");
  return office.id;
}

/** Calls that take text, each handed a value that is not a string where the
 *  text goes. The casts stand in for a caller with no types, such as a
 *  command log replayed from JSON. */
type Call = (engine: WasmEngine, office: number, bad: unknown) => unknown;
const TEXT_CALLS: [string, Call][] = [
  ["labelUnit", (e, office, bad) => e.labelUnit(office, bad as string)],
  ["nameTower", (e, _office, bad) => e.nameTower(bad as string)],
  ["logLine", (e, _office, bad) => e.logLine(bad as string, 0)],
  ["setLabel", (e, office, bad) => e.setLabel(office, bad as string)],
  ["setTowerName", (e, _office, bad) => e.setTowerName(bad as string)],
  ["loadVctower", (e, _office, bad) => e.loadVctower(bad as string)],
  ["loadSave", (e, _office, bad) => e.loadSave(bad as string)],
];

/** The same good edits and an hour of play, on any engine. */
function playOn(engine: WasmEngine, office: number): { state: string; crowd: string } {
  engine.labelUnit(office, "Corner suite");
  engine.nameTower("Twin Tower");
  for (let i = 0; i < 60; i++) engine.tick(1);
  return { state: engine.stateDigest(), crowd: engine.crowdDigest() };
}

describe("text arguments that are not strings", () => {
  it("refuses a number, a boolean and an object with a TypeError and leaves the instance whole", () => {
    const refused = tower();
    const twin = tower();
    try {
      const office = anOffice(refused);
      expect(anOffice(twin)).toBe(office);
      const before = refused.stateDigest();
      for (const [name, call] of TEXT_CALLS) {
        for (const bad of [5, true, { length: 3 }]) {
          expect(() => call(refused, office, bad), `${name}(${JSON.stringify(bad)})`).toThrow(
            new TypeError(`expected a string argument, found ${typeof bad}`),
          );
        }
      }
      expect(refused.stateDigest()).toBe(before);
      expect(refused.unitLabel(office)).toBe(twin.unitLabel(office));
      expect(refused.towerName()).toBe(twin.towerName());

      expect(playOn(refused, office)).toEqual(playOn(twin, office));
      expect(refused.unitLabel(office)).toBe("Corner suite");
      expect(refused.towerName()).toBe("Twin Tower");
    } finally {
      refused.free();
      twin.free();
    }
  });

  it("still takes null for a name that may be cleared", () => {
    const engine = tower();
    try {
      engine.nameTower("Named");
      expect(engine.nameTower(null)[0]).toBe(1);
      expect(engine.towerName()).toBeUndefined();
    } finally {
      engine.free();
    }
  });
});
