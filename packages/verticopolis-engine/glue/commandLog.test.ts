import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import {
  ADVANCE_MAX_MINUTES,
  recordNewGame,
  replayCommandLog,
  type CommandLog,
  type CommandLogModule,
  type LoggedEngine,
  type ReplayLimits,
} from "../src/port/commandLog.ts";
import { PortCodes } from "../src/port/portCodes.ts";
import { conformanceFile } from "./paths.ts";
import { wasm } from "./wasmEngine.ts";

/**
 * Command logs (#167) on the Rust engine through WASM: a game played through
 * a recorded port, the frontend's reads mixed in, replays to the same
 * `stateDigest` and `crowdDigest` on a fresh engine from the log alone.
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
    const digests = { state: recording.port.stateDigest(), crowd: recording.port.crowdDigest() };
    return { log: recording.log(), digest: digests, built };
  } finally {
    recording.port.free();
  }
}

/** Room for the longest game recorded here (2,400 frames), and no more
 *  than a few times that. */
const limits: ReplayLimits = { maxCalls: 10_000, maxMinutes: 2_400 * 30 };

function replayed(log: unknown, within: ReplayLimits = limits): { state: string; crowd: string } {
  const { engine, digest, crowdDigest } = replayCommandLog(mod(), log, within);
  engine.free();
  return { state: digest, crowd: crowdDigest };
}

describe("command logs on the Rust engine", () => {
  it("replay a played game to the digest it reached, from the log's JSON alone", () => {
    const { log, digest, built } = recorded(1, "classic", "towerone-star4.vctower", 2400);
    expect(built).toEqual([1, 1]);
    const json = JSON.parse(JSON.stringify(log)) as CommandLog;
    expect(json.entries.some(([call]) => call === "viewFrame" || call === "quoteBuild")).toBe(false);
    expect(replayed(json)).toEqual(digest);
  });

  it("replay a Modern game too", () => {
    const { log, digest, built } = recorded(5, "modern", "split-tower.vctower", 1200);
    expect(built).toEqual([1, 1]);
    expect(replayed(JSON.parse(JSON.stringify(log)))).toEqual(digest);
  });

  it("miss the digest when a call is left out, so every call counts", () => {
    const { log, digest } = recorded(1, "classic", "towerone-star4.vctower", 400);
    const withoutTicks = { ...log, entries: log.entries.filter(([call]) => call !== "tick") };
    expect(replayed(withoutTicks).state).not.toBe(digest.state);
    const withoutBuilds = { ...log, entries: log.entries.filter(([call]) => call !== "buildAt") };
    expect(replayed(withoutBuilds).state).not.toBe(digest.state);
  });

  it("refuse a log whose engine identity is not this engine's", () => {
    const { log } = recorded(1, "classic", "towerone-star4.vctower", 10);
    expect(() => replayed({ ...log, engine: `${log.engine} ` })).toThrow(/written by another engine/);
  });

  it("refuse an endless or overlong tick from an untrusted log before it runs", () => {
    const { log } = recorded(1, "classic", "towerone-star4.vctower", 10);
    const endless = { ...log, entries: [...log.entries, ["tick", [{ $: "inf" }]]] };
    expect(() => replayed(JSON.parse(JSON.stringify(endless)))).toThrow(/ticks an endless time/);
    const overlong = { ...log, entries: [...log.entries, ["tick", [1e7]]] };
    expect(() => replayed(overlong)).toThrow(/more than 72000 game minutes/);
  });

  it("record and replay a tick the engine runs as no step: negative, NaN or missing", () => {
    const recording = recordNewGame(mod(), 3, "classic");
    try {
      recording.port.loadVctower(readFileSync(conformanceFile("conformance/fixtures/towerone-star4.vctower"), "utf8"));
      recording.port.tick(10);
      const before = recording.port.stateDigest();
      for (const minutes of [-5, NaN, -Infinity, undefined]) recording.port.tick(minutes as number);
      expect(recording.port.stateDigest()).toBe(before);
      recording.port.tick(10);
      const digest = { state: recording.port.stateDigest(), crowd: recording.port.crowdDigest() };
      expect(replayed(JSON.parse(JSON.stringify(recording.log())))).toEqual(digest);
    } finally {
      recording.port.free();
    }
  });

  it("replay a no-step tick on a creative tower, which still refills its funds", () => {
    const recording = recordNewGame(mod(), 4, "modern");
    try {
      const port = recording.port;
      port.loadVctower(readFileSync(conformanceFile("conformance/fixtures/split-tower.vctower"), "utf8"));
      port.setCreative(true);
      const office = new PortCodes(port).code("kinds", "office");
      const spot = openSpot(port, office);
      port.buildAt(office, spot.floor, spot.x);
      const spent = port.stateDigest();
      for (const minutes of [-5, NaN, undefined]) port.tick(minutes as number);
      const digest = { state: port.stateDigest(), crowd: port.crowdDigest() };
      expect(digest.state).not.toBe(spent);
      const log = JSON.parse(JSON.stringify(recording.log())) as CommandLog;
      expect(replayed(log)).toEqual(digest);
      const withoutTicks = { ...log, entries: log.entries.filter(([call]) => call !== "tick") };
      expect(replayed(withoutTicks).state).toBe(spent);
    } finally {
      recording.port.free();
    }
  });

  it("never step more than ADVANCE_MAX_MINUTES in one advance, however much it is owed", () => {
    // Steady speeds whose step is 10, 15 and 20 minutes, then speeds and carries
    // far past any cap, each on a fresh game so the clock starts the same.
    const asks: [number, number, number, boolean][] = [
      [1e12, 1e9, 600, true],
      [1e12, 1e9, 900, true],
      [1e12, 1e9, 1_200, true],
      [1e12, 1e9, 1e6, false],
      [29.9, 1e9, 1e300, true],
    ];
    const moved = asks.map(([owed, dtMs, minutesPerSecond, steady]) => {
      const engine = mod().Engine.newGame(1, "classic") as LoggedEngine & { stateView(): string };
      try {
        const clock = () => (JSON.parse(engine.stateView()) as { minutes: number }).minutes;
        const before = clock();
        engine.advance(owed, dtMs, minutesPerSecond, steady, true);
        return clock() - before;
      } finally {
        engine.free();
      }
    });
    for (const minutes of moved) expect(minutes).toBeLessThanOrEqual(ADVANCE_MAX_MINUTES);
    expect(Math.max(...moved)).toBe(ADVANCE_MAX_MINUTES);
  });

  it("fit a recorded game in the minutes its calls can run", () => {
    const { log, digest } = recorded(1, "classic", "towerone-star4.vctower", 400);
    expect(replayed(log, { maxCalls: 1_000, maxMinutes: 400 * 30 })).toEqual(digest);
    expect(() => replayed(log, { maxCalls: 1_000, maxMinutes: 60 })).toThrow(/game minutes/);
  });
});

describe("host calls in a command log on the Rust engine (#178)", () => {
  /** A frontend's own call that changes the tower through the engine it is
   *  handed: builds an office at the first open spot and names the tower. */
  const hostCalls = {
    openOffice: (engine: LoggedEngine, name: string) => {
      const office = new PortCodes(engine).code("kinds", "office");
      const spot = openSpot(engine, office);
      engine.nameTower(name);
      return engine.buildAt(office, spot.floor, spot.x)[0];
    },
  };

  it("replay a host call that changed the tower to the digest it reached", () => {
    const recording = recordNewGame(mod(), 2, "modern", { hostCalls });
    try {
      recording.port.loadVctower(readFileSync(conformanceFile("conformance/fixtures/split-tower.vctower"), "utf8"));
      play(recording.port, 120);
      const before = recording.port.stateDigest();
      expect(recording.host.openOffice!("Host Tower")).toBe(1);
      expect(recording.port.stateDigest()).not.toBe(before);
      // Ninety frames more: time passes with the host call's office open.
      play(recording.port, 90);
      const digest = { state: recording.port.stateDigest(), crowd: recording.port.crowdDigest() };
      const log = JSON.parse(JSON.stringify(recording.log())) as CommandLog;
      expect(log.entries.filter(([call]) => call === "host:openOffice")).toEqual([["host:openOffice", ["Host Tower"]]]);
      const { engine, digest: state, crowdDigest } = replayCommandLog(mod(), log, limits, { hostCalls });
      engine.free();
      expect({ state, crowd: crowdDigest }).toEqual(digest);
      const without = { ...log, entries: log.entries.filter(([call]) => call !== "host:openOffice") };
      expect(replayed(without, limits).state).not.toBe(digest.state);
      expect(() => replayed(log)).toThrow(/calls host:openOffice, which a log does not carry/);
    } finally {
      recording.port.free();
    }
  });
});
