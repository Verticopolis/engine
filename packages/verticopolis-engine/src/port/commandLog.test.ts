import { describe, expect, it, vi } from "vitest";
import {
  ADVANCE_MAX_MINUTES,
  COMMAND_LOG_FORMAT,
  decodeArg,
  encodeArg,
  parseCommandLog,
  recordNewGame,
  replayCommandLog,
  tickMinutes,
  type CommandLogModule,
  type LoggedEngine,
  type ReplayLimits,
} from "./commandLog.ts";

/** Limits no test log here comes near, unless the test is about them. */
const roomy: ReplayLimits = { maxCalls: 1_000, maxMinutes: 100_000 };

/** A stand-in engine: the spies a test hands it, plus a digest and free. */
function fakeEngine(methods: Record<string, (...args: never[]) => unknown> = {}) {
  return {
    tick: vi.fn(),
    buildAt: vi.fn(() => new Float64Array([1, 0])),
    paintTiles: vi.fn(),
    loadVctowerBytes: vi.fn(),
    nameTower: vi.fn(),
    viewFrame: vi.fn(() => new Float64Array([7])),
    quoteBuild: vi.fn(),
    stateDigest: vi.fn(() => "digest"),
    crowdDigest: vi.fn(() => "crowd"),
    free: vi.fn(),
    startFire: vi.fn(),
    ...methods,
  };
}

function fakeModule(engine = fakeEngine(), identity = "engine-a") {
  const newGame = vi.fn(() => engine as unknown as LoggedEngine);
  const mod: CommandLogModule = { Engine: { newGame }, engineIdentity: () => identity };
  return { mod, newGame, engine };
}

const log = (entries: unknown[], over: Record<string, unknown> = {}) => ({
  format: COMMAND_LOG_FORMAT,
  engine: "engine-a",
  start: { newGame: { seed: 7, mode: "modern" } },
  entries,
  ...over,
});

describe("encodeArg and decodeArg", () => {
  it("keep every value a port call takes, exactly", () => {
    const values = [0, 1.5, -2, 1e-300, "text", "", true, false, null];
    for (const value of values) expect(decodeArg(JSON.parse(JSON.stringify(encodeArg(value, "x"))))).toBe(value);
    for (const value of [NaN, Infinity, -Infinity, -0, undefined]) {
      expect(Object.is(decodeArg(JSON.parse(JSON.stringify(encodeArg(value, "x")))), value)).toBe(true);
    }
  });

  it("writes typed arrays as their bytes, NaN and -0 included", () => {
    const tiles = new Float64Array([1, -0, NaN, 0.1]);
    const back = decodeArg(JSON.parse(JSON.stringify(encodeArg(tiles, "x")))) as Float64Array;
    expect(back).toBeInstanceOf(Float64Array);
    expect(back[0]).toBe(1);
    expect(Object.is(back[1], -0)).toBe(true);
    expect(Number.isNaN(back[2])).toBe(true);
    expect(back[3]).toBe(0.1);
    const bytes = new Uint8Array([0, 255, 3]);
    expect([...(decodeArg(encodeArg(bytes, "x")) as Uint8Array)]).toEqual([0, 255, 3]);
  });

  it("reads a typed array view at an offset", () => {
    const view = new Float64Array(new Float64Array([9, 1, 2]).buffer, 8, 2);
    expect([...(decodeArg(encodeArg(view, "x")) as Float64Array)]).toEqual([1, 2]);
  });

  it("refuses what the format does not hold", () => {
    expect(() => encodeArg({ a: 1 }, "setSchedule")).toThrow(/setSchedule took an argument a log cannot hold/);
    expect(() => encodeArg([1], "x")).toThrow(/cannot hold/);
    for (const bad of [{ $: "zero" }, { f64: 3 }, { u8: "AA", more: 1 }, [1], { f64: "AAA=" }]) {
      expect(() => decodeArg(bad)).toThrow(/command log/);
    }
  });
});

describe("recordNewGame", () => {
  it("founds the game and records each call before it runs, reads left out", () => {
    const { mod, newGame, engine } = fakeModule();
    const { port, log: current } = recordNewGame(mod, 7, "modern");
    expect(newGame).toHaveBeenCalledWith(7, "modern");
    port.tick(1.25);
    expect(port.viewFrame(true)).toEqual(new Float64Array([7]));
    port.quoteBuild(1, 2, 3);
    expect(port.buildAt(4, 1, 10)).toEqual(new Float64Array([1, 0]));
    port.nameTower(undefined);
    expect(engine.buildAt).toHaveBeenCalledWith(4, 1, 10);
    expect(current()).toEqual(
      log([
        ["tick", [1.25]],
        ["buildAt", [4, 1, 10]],
        ["nameTower", [{ $: "undefined" }]],
      ]),
    );
  });

  it("writes a run of the same call once, with its count", () => {
    const { mod } = fakeModule();
    const { port, log: current } = recordNewGame(mod, 1, "classic");
    port.tick(1);
    port.tick(1);
    port.tick(1);
    port.tick(2);
    port.tick(1);
    expect(current().entries).toEqual([
      ["tick", [1], 3],
      ["tick", [2]],
      ["tick", [1]],
    ]);
  });

  it("copies a buffer the caller reuses", () => {
    const { mod } = fakeModule();
    const { port, log: current } = recordNewGame(mod, 1, "classic");
    const tiles = new Float64Array([3, 4]);
    port.paintTiles(1, 0, tiles);
    tiles[0] = 99;
    port.paintTiles(1, 0, tiles);
    const [first, second] = current().entries;
    expect([...(decodeArg(first![1][2]) as Float64Array)]).toEqual([3, 4]);
    expect([...(decodeArg(second![1][2]) as Float64Array)]).toEqual([99, 4]);
  });

  it("hands back a snapshot that later calls do not change", () => {
    const { mod } = fakeModule();
    const { port, log: current } = recordNewGame(mod, 1, "classic");
    port.tick(1);
    const before = current();
    port.tick(1);
    expect(before.entries).toEqual([["tick", [1]]]);
  });

  it("hands back snapshots a caller cannot change for the recorder or a later snapshot", () => {
    const { mod } = fakeModule();
    const { port, log: current } = recordNewGame(mod, 1, "classic");
    port.paintTiles(1, 0, new Float64Array([3]));
    port.buildAt(NaN, 1, 2);
    const first = current() as unknown as { start: { newGame: { seed: number } }; entries: unknown[][] };
    (first.entries[0]![1] as unknown[]).push(9);
    first.entries.push(["tick", [1]]);
    expect(() => {
      first.start.newGame.seed = 2;
    }).toThrow(TypeError);
    expect(() => {
      (first.entries[1]![1] as { $: string }[])[0]!.$ = "inf";
    }).toThrow(TypeError);
    expect(current()).toEqual({
      format: COMMAND_LOG_FORMAT,
      engine: "engine-a",
      start: { newGame: { seed: 1, mode: "classic" } },
      entries: [
        ["paintTiles", [1, 0, encodeArg(new Float64Array([3]), "x")]],
        ["buildAt", [{ $: "nan" }, 1, 2]],
      ],
    });
  });

  it("records a tick the engine runs as no step, which the replay takes", () => {
    const { mod, engine } = fakeModule();
    const { port, log: current } = recordNewGame(mod, 1, "classic");
    for (const minutes of [-5, NaN, -Infinity, undefined]) port.tick(minutes as number);
    expect(engine.tick).toHaveBeenCalledTimes(4);
    const replay = fakeModule();
    replayCommandLog(replay.mod, JSON.parse(JSON.stringify(current())), { ...roomy, maxMinutes: 0 });
    expect(replay.engine.tick.mock.calls.map(([minutes]) => minutes)).toEqual([-5, NaN, -Infinity, undefined]);
  });

  it("refuses an endless tick or one that is not a number before the log or the engine sees it", () => {
    const { mod, engine } = fakeModule();
    const { port, log: current } = recordNewGame(mod, 1, "classic");
    expect(() => port.tick(Infinity)).toThrow(/port ticks an endless time/);
    expect(() => port.tick("5" as unknown as number)).toThrow(/port ticks a time that is not a number/);
    expect(engine.tick).not.toHaveBeenCalled();
    expect(current().entries).toEqual([]);
  });

  it("records a call that throws, so a replay throws there too", () => {
    const { mod } = fakeModule(
      fakeEngine({
        tick: () => {
          throw new Error("trap");
        },
      }),
    );
    const { port, log: current } = recordNewGame(mod, 1, "classic");
    expect(() => port.tick(1)).toThrow("trap");
    expect(current().entries).toEqual([["tick", [1]]]);
  });

  it("offers no call the port does not list", () => {
    const { mod } = fakeModule();
    const { port } = recordNewGame(mod, 1, "classic");
    expect((port as unknown as Record<string, unknown>).startFire).toBeUndefined();
    expect(port.stateDigest()).toBe("digest");
    expect(port.crowdDigest()).toBe("crowd");
  });

  it("refuses a seed a log could not replay, before founding a game", () => {
    const { mod, newGame } = fakeModule();
    for (const seed of [-1, 1.5, 2 ** 32, NaN]) {
      expect(() => recordNewGame(mod, seed, "classic")).toThrow(/seed must be a whole number/);
    }
    expect(newGame).not.toHaveBeenCalled();
    expect(recordNewGame(mod, 2 ** 32 - 1, "classic").log().start.newGame.seed).toBe(2 ** 32 - 1);
  });

  it("refuses a package that cannot say its identity", () => {
    const { mod } = fakeModule();
    expect(() => recordNewGame({ Engine: mod.Engine }, 1, "classic")).toThrow(/cannot say its identity/);
  });
});

describe("tickMinutes", () => {
  it("counts the minutes a tick steps, and 0 for one the engine runs as no step", () => {
    expect(tickMinutes(12.5, "t")).toBe(12.5);
    for (const minutes of [0, -0, -1, NaN, -Infinity, undefined]) expect(tickMinutes(minutes, "t")).toBe(0);
  });
});

describe("parseCommandLog", () => {
  it("accepts a log the recorder writes", () => {
    const value = log([
      ["tick", [1], 2],
      ["buildAt", [4, 1, 10]],
    ]);
    const parsed = parseCommandLog(value, roomy);
    expect(parsed).toEqual(value);
    expect(parsed).not.toBe(value);
    expect(Object.isFrozen(parsed.entries[0])).toBe(true);
  });

  it("refuses a bad format, identity or start", () => {
    expect(() => parseCommandLog(null, roomy)).toThrow(/not an object/);
    expect(() => parseCommandLog(log([], { format: 2 }), roomy)).toThrow(/format 2 is not 1/);
    expect(() => parseCommandLog(log([], { engine: "" }), roomy)).toThrow(/no engine identity/);
    expect(() => parseCommandLog(log([], { start: { newGame: { seed: -1, mode: "classic" } } }), roomy)).toThrow(
      /start/,
    );
    expect(() => parseCommandLog(log([], { start: { newGame: { seed: 1.5, mode: "classic" } } }), roomy)).toThrow(
      /start/,
    );
    expect(() => parseCommandLog(log([], { start: { vctower: "AA" } }), roomy)).toThrow(/start/);
    expect(() => parseCommandLog(log([], { entries: {} }), roomy)).toThrow(/not a list/);
  });

  it("refuses a call a log does not carry: a read, a tooling op, or no call", () => {
    expect(() => parseCommandLog(log([["viewFrame", [true]]]), roomy)).toThrow(/entry 1 calls viewFrame/);
    expect(() => parseCommandLog(log([["startFire", []]]), roomy)).toThrow(/calls startFire/);
    expect(() => parseCommandLog(log([["free", []]]), roomy)).toThrow(/calls free/);
    expect(() => parseCommandLog(log([["constructor", []]]), roomy)).toThrow(/calls constructor/);
    expect(() => parseCommandLog(log([["tick"]]), roomy)).toThrow(/malformed/);
    expect(() => parseCommandLog(log([["tick", 1]]), roomy)).toThrow(/no argument list/);
  });

  it("refuses a bad argument or count", () => {
    expect(() => parseCommandLog(log([["tick", [{ $: "huge" }]]]), roomy)).toThrow(/argument/);
    expect(() => parseCommandLog(log([["tick", [1], 1]]), roomy)).toThrow(/repeats/);
    expect(() => parseCommandLog(log([["tick", [1], 0]]), roomy)).toThrow(/repeats/);
    expect(() => parseCommandLog(log([["tick", [1], 2.5]]), roomy)).toThrow(/repeats/);
  });

  it("refuses more calls than the cap, repeats counted", () => {
    const limits = { ...roomy, maxCalls: 2 };
    expect(() => parseCommandLog(log([["tick", [1], 3]]), limits)).toThrow(/more than 2 calls/);
    expect(parseCommandLog(log([["tick", [1], 2]]), limits).entries).toHaveLength(1);
  });

  it("refuses an endless tick or one that is not a number", () => {
    expect(() => parseCommandLog(log([["tick", [{ $: "inf" }]]]), roomy)).toThrow(/entry 1 ticks an endless time/);
    for (const minutes of ["5", null, true]) {
      expect(() => parseCommandLog(log([["tick", [minutes]]]), roomy)).toThrow(
        /entry 1 ticks a time that is not a number/,
      );
    }
  });

  it("takes a tick the engine runs as no step, and counts it as 0 minutes", () => {
    const limits = { ...roomy, maxMinutes: 0 };
    const noSteps = [{ $: "-inf" }, { $: "nan" }, { $: "undefined" }, { $: "-0" }, -1, 0];
    const parsed = parseCommandLog(log([...noSteps.map((minutes) => ["tick", [minutes]]), ["tick", []]]), limits);
    expect(parsed.entries).toHaveLength(noSteps.length + 1);
  });

  it("refuses more game minutes than the cap: ticks, repeats and stepping advances counted", () => {
    const limits = { ...roomy, maxMinutes: 100 };
    expect(parseCommandLog(log([["tick", [25], 4]]), limits).entries).toHaveLength(1);
    expect(() =>
      parseCommandLog(
        log([
          ["tick", [25], 4],
          ["tick", [0.5]],
        ]),
        limits,
      ),
    ).toThrow(/more than 100 game minutes/);
    expect(() => parseCommandLog(log([["tick", [1e300]]]), limits)).toThrow(/more than 100 game minutes/);
    const stepping = ["advance", [0, 16.6, 12, false, true]];
    const owing = ["advance", [0, 16.6, 12, false, false]];
    expect(ADVANCE_MAX_MINUTES).toBe(30);
    expect(
      parseCommandLog(
        log([
          [...stepping, 3],
          ["tick", [10]],
        ]),
        limits,
      ).entries,
    ).toHaveLength(2);
    expect(() => parseCommandLog(log([[...stepping, 4]]), limits)).toThrow(/more than 100 game minutes/);
    expect(parseCommandLog(log([[...owing, 50]]), limits).entries).toHaveLength(1);
  });

  it("needs both limits, each a finite number, 0 or more", () => {
    const value = log([]);
    for (const bad of [undefined, NaN, Infinity, -1, "5"]) {
      expect(() => parseCommandLog(value, { ...roomy, maxCalls: bad as number })).toThrow(/maxCalls must be/);
      expect(() => parseCommandLog(value, { ...roomy, maxMinutes: bad as number })).toThrow(/maxMinutes must be/);
    }
    expect(() => parseCommandLog(value, undefined as unknown as ReplayLimits)).toThrow(/maxCalls must be/);
    expect(parseCommandLog(value, { maxCalls: 0, maxMinutes: 0 })).toEqual(value);
  });
});

describe("replayCommandLog", () => {
  it("plays the entries in order, repeats included, and answers the digest", () => {
    const { mod, newGame, engine } = fakeModule();
    const tiles = encodeArg(new Float64Array([5, 6]), "paintTiles");
    const result = replayCommandLog(
      mod,
      log([
        ["tick", [{ $: "-0" }], 2],
        ["paintTiles", [1, 0, tiles]],
      ]),
      roomy,
    );
    expect(newGame).toHaveBeenCalledWith(7, "modern");
    expect(engine.tick).toHaveBeenCalledTimes(2);
    expect(Object.is(engine.tick.mock.calls[0]![0], -0)).toBe(true);
    expect([...((engine.paintTiles.mock.calls[0] as unknown[])[2] as Float64Array)]).toEqual([5, 6]);
    expect(result).toEqual({ engine, digest: "digest", crowdDigest: "crowd" });
  });

  it("refuses a log another engine wrote, before founding a game", () => {
    const { mod, newGame } = fakeModule(fakeEngine(), "engine-b");
    expect(() => replayCommandLog(mod, log([]), roomy)).toThrow(/written by another engine/);
    expect(newGame).not.toHaveBeenCalled();
  });

  it("frees the engine when a call throws", () => {
    const engine = fakeEngine({
      buildAt: () => {
        throw new Error("trap");
      },
    });
    const { mod } = fakeModule(engine);
    expect(() => replayCommandLog(mod, log([["buildAt", [1, 1, 1]]]), roomy)).toThrow("trap");
    expect(engine.free).toHaveBeenCalled();
  });

  it("plays the values it checked, read once", () => {
    const { mod, engine } = fakeModule();
    let reads = 0;
    const entry = ["tick", [5]];
    const value = log([]);
    Object.defineProperty(value, "entries", {
      get: () => {
        reads += 1;
        return reads === 1 ? [entry] : [["tick", [1e9]]];
      },
    });
    const sneaky = [] as unknown[];
    Object.defineProperty(sneaky, 0, { get: () => (reads++ === 1 ? 5 : 1e9), enumerable: true });
    const second = log([["tick", sneaky]]);
    replayCommandLog(mod, value, { ...roomy, maxMinutes: 10 });
    expect(reads).toBe(1);
    reads = 1;
    replayCommandLog(mod, second, { ...roomy, maxMinutes: 10 });
    expect(engine.tick.mock.calls).toEqual([[5], [5]]);
  });

  it("applies the call cap", () => {
    const { mod, newGame } = fakeModule();
    expect(() => replayCommandLog(mod, log([["tick", [1], 5]]), { ...roomy, maxCalls: 4 })).toThrow(/more than 4/);
    expect(newGame).not.toHaveBeenCalled();
  });

  it("refuses an endless or overlong tick before founding a game", () => {
    const { mod, newGame, engine } = fakeModule();
    expect(() => replayCommandLog(mod, log([["tick", [{ $: "inf" }]]]), roomy)).toThrow(/ticks an endless time/);
    expect(() => replayCommandLog(mod, log([["tick", [1e7]]]), roomy)).toThrow(/game minutes/);
    expect(newGame).not.toHaveBeenCalled();
    expect(engine.tick).not.toHaveBeenCalled();
  });
});
