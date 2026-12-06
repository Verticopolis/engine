import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  recordNewGame,
  replayCommandLog,
  type CommandLog,
  type CommandLogModule,
  type LoggedEngine,
} from "../src/port/commandLog.ts";
import { PortCodes } from "../src/port/portCodes.ts";
import { conformanceFile } from "./paths.ts";
import { wasm } from "./wasmEngine.ts";

/**
 * Command logs (#167) on the Rust engine through WASM: a game played through
 * a recorded port, the frontend's reads mixed in, replays to the same
 * `stateDigest` on a fresh engine from the log alone.
 */

const mod = (): CommandLogModule => wasm() as unknown as CommandLogModule;

/** Where an office can go now: the first spot the engine's quote accepts. */
function openSpot(port: LoggedEngine, office: number): { floor: number; x: number } {
  for (let floor = 1; floor < 120; floor++) {
    for (let x = 0; x < 600; x += 5) if (port.quoteBuild(office, floor, x)[0] === 1) return { floor, x };
  }
  throw new Error("no open spot for an office");
}

/** Frames of play: varied `dt` floats through `tick` and the fixed step,
 *  the reads a frontend makes between them, and two offices built, the
 *  second undone. Answers each build's `ok`. */
function play(port: LoggedEngine, frames: number): number[] {
  const codes = new PortCodes(port);
  const office = codes.code("kinds", "office");
  const built: number[] = [];
  let owed = 0;
  for (let frame = 0; frame < frames; frame++) {
    if (frame % 3 === 0) {
      port.tick(0.37 + (frame % 7) * 0.013);
    } else {
      owed = port.advance(owed, 16.6 + (frame % 5) * 0.21, 12, frame % 11 !== 0, true)[1]!;
    }
    if (frame % 40 === 0) {
      port.viewFrame(true);
      port.drainEvents();
      port.setPeopleWindow(0, 20, 0, 300);
      port.quoteBuild(office, 2, 180);
      port.hotspot();
      port.statsSheet();
      port.congestion();
      port.queueView();
      port.exportVctower("command-log-test", 1_700_000_000_000);
    }
    if (frame === 100 || frame === 200) {
      const spot = openSpot(port, office);
      if (frame === 200) port.undoCapture("build");
      built.push(port.buildAt(office, spot.floor, spot.x)[0]!);
      if (frame === 200) port.undoCommit();
    }
    if (frame === 300) port.undo();
  }
  return built;
}

function recorded(seed: number, mode: string, fixture: string, frames: number) {
  const recording = recordNewGame(mod(), seed, mode);
  try {
    recording.port.loadVctower(readFileSync(conformanceFile(`conformance/fixtures/${fixture}`), "utf8"));
    const built = play(recording.port, frames);
    return { log: recording.log(), digest: recording.port.stateDigest(), built };
  } finally {
    recording.port.free();
  }
}

function replayed(log: unknown): string {
  const { engine, digest } = replayCommandLog(mod(), log);
  engine.free();
  return digest;
}

describe("command logs on the Rust engine", () => {
  it("replay a played game to the digest it reached, from the log's JSON alone", () => {
    const { log, digest, built } = recorded(1, "classic", "towerone-star4.vctower", 2400);
    expect(built).toEqual([1, 1]);
    const json = JSON.parse(JSON.stringify(log)) as CommandLog;
    expect(json.entries.some(([call]) => call === "viewFrame" || call === "quoteBuild")).toBe(false);
    expect(replayed(json)).toBe(digest);
  });

  it("replay a Modern game too", () => {
    const { log, digest, built } = recorded(5, "modern", "split-tower.vctower", 1200);
    expect(built).toEqual([1, 1]);
    expect(replayed(JSON.parse(JSON.stringify(log)))).toBe(digest);
  });

  it("miss the digest when a call is left out, so every call counts", () => {
    const { log, digest } = recorded(1, "classic", "towerone-star4.vctower", 400);
    const withoutTicks = { ...log, entries: log.entries.filter(([call]) => call !== "tick") };
    expect(replayed(withoutTicks)).not.toBe(digest);
    const withoutBuilds = { ...log, entries: log.entries.filter(([call]) => call !== "buildAt") };
    expect(replayed(withoutBuilds)).not.toBe(digest);
  });

  it("refuse a log whose engine identity is not this engine's", () => {
    const { log } = recorded(1, "classic", "towerone-star4.vctower", 10);
    expect(() => replayed({ ...log, engine: `${log.engine} ` })).toThrow(/written by another engine/);
  });
});
