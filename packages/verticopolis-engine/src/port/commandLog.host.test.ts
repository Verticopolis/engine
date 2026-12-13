import { describe, expect, it, vi } from "vitest";
import {
  COMMAND_LOG_FORMAT,
  parseCommandLog,
  recordNewGame,
  replayCommandLog,
  type CommandLogModule,
  type LoggedEngine,
  type ReplayLimits,
} from "./commandLog.ts";

/** A frontend's own calls in a command log (#178), on a stand-in engine. */

const roomy: ReplayLimits = { maxCalls: 1_000, maxMinutes: 100_000 };

function fakeEngine() {
  return {
    tick: vi.fn(),
    buildAt: vi.fn(() => new Float64Array([1, 0])),
    stateDigest: vi.fn(() => "digest"),
    crowdDigest: vi.fn(() => "crowd"),
    free: vi.fn(),
  };
}

function fakeModule(engine = fakeEngine()) {
  const mod: CommandLogModule = {
    Engine: { newGame: vi.fn(() => engine as unknown as LoggedEngine) },
    engineIdentity: () => "engine-a",
  };
  return { mod, engine };
}

const log = (entries: unknown[]) => ({
  format: COMMAND_LOG_FORMAT,
  engine: "engine-a",
  start: { newGame: { seed: 7, mode: "modern" } },
  entries,
});

describe("host calls", () => {
  it("are recorded in order with the port's and run on the engine itself", () => {
    const { mod, engine } = fakeModule();
    const install = vi.fn(
      (on: LoggedEngine, settings: string, seed: number) => `${settings}:${seed}:${on === (engine as unknown)}`,
    );
    const recording = recordNewGame(mod, 7, "modern", { hostCalls: { install } });
    recording.port.tick(1);
    expect(recording.host.install!("{}", 9)).toBe("{}:9:true");
    recording.port.buildAt(4, 1, 10);
    expect(install).toHaveBeenCalledWith(engine, "{}", 9);
    expect(recording.log().entries).toEqual([
      ["tick", [1]],
      ["host:install", ["{}", 9]],
      ["buildAt", [4, 1, 10]],
    ]);
  });

  it("write a run of the same call once, and encode arguments as port calls do", () => {
    const { mod } = fakeModule();
    const answer = vi.fn(() => true);
    const recording = recordNewGame(mod, 7, "modern", { hostCalls: { answer } });
    recording.host.answer!(true);
    recording.host.answer!(true);
    recording.host.answer!(undefined);
    expect(recording.log().entries).toEqual([
      ["host:answer", [true], 2],
      ["host:answer", [{ $: "undefined" }]],
    ]);
  });

  it("are written before they run, so one that throws is in the log", () => {
    const { mod } = fakeModule();
    const recording = recordNewGame(mod, 7, "modern", {
      hostCalls: {
        fails: () => {
          throw new Error("refused");
        },
      },
    });
    expect(() => recording.host.fails!(1)).toThrow("refused");
    expect(recording.log().entries).toEqual([["host:fails", [1]]]);
  });

  it("leave a recording without them as it was", () => {
    const { mod } = fakeModule();
    expect(recordNewGame(mod, 7, "modern").host).toEqual({});
  });

  it("must be named functions", () => {
    const { mod } = fakeModule();
    for (const hostCalls of [{ "": () => 1 }, { x: 1 }, [() => 1], null]) {
      expect(() => recordNewGame(mod, 7, "modern", { hostCalls: hostCalls as never })).toThrow(/host call/);
    }
  });

  it("run to their end: an async one is refused, and one that answers a promise throws", () => {
    const { mod, engine } = fakeModule();
    // Codex's case: the tick after the await would land after the digest.
    const bump = async (on: LoggedEngine) => {
      await Promise.resolve();
      on.tick(1);
    };
    expect(() => recordNewGame(mod, 7, "modern", { hostCalls: { bump } })).toThrow(/host call "bump" is async/);
    expect(() => replayCommandLog(mod, log([]), roomy, { hostCalls: { bump } })).toThrow(/is async/);

    const later = () => Promise.resolve(1);
    const recording = recordNewGame(mod, 7, "modern", { hostCalls: { later } });
    expect(() => recording.host.later()).toThrow(/host:later answered a promise/);
    expect(() => replayCommandLog(mod, log([["host:later", []]]), roomy, { hostCalls: { later } })).toThrow(
      /host:later answered a promise/,
    );
    expect(engine.free).toHaveBeenCalled();
  });

  it("replay through the replay's own calls, in order with the port's", () => {
    const { mod, engine } = fakeModule();
    const order: string[] = [];
    engine.tick.mockImplementation(() => order.push("tick"));
    const install = vi.fn((on: LoggedEngine, settings: string) => {
      expect(on).toBe(engine);
      order.push(`install ${settings}`);
    });
    const value = log([
      ["tick", [1]],
      ["host:install", ["{}"], 2],
      ["tick", [1]],
    ]);
    const result = replayCommandLog(mod, value, roomy, { hostCalls: { install } });
    expect(result.digest).toBe("digest");
    expect(order).toEqual(["tick", "install {}", "install {}", "tick"]);
  });

  it("refuse, before anything runs, a log naming a host call the reader was not given", () => {
    const { mod } = fakeModule();
    const value = log([["host:install", ["{}"]]]);
    expect(() => parseCommandLog(value, roomy)).toThrow(/entry 1 calls host:install, which a log does not carry/);
    expect(() => replayCommandLog(mod, value, roomy, { hostCalls: { answer: () => true } })).toThrow(
      /calls host:install/,
    );
    expect(mod.Engine.newGame).not.toHaveBeenCalled();
    expect(() => parseCommandLog(log([["host:", []]]), roomy, { hostCalls: { install: () => 1 } })).toThrow(
      /calls host:/,
    );
    expect(() => parseCommandLog(log([["host:toString", []]]), roomy, { hostCalls: {} })).toThrow(/host:toString/);
  });

  it("replay each repeat with its own copy of a buffer the call writes to", () => {
    const run = () => {
      let total = 0;
      const bump = (_on: LoggedEngine, bytes: Uint8Array) => {
        total += bytes[0]!;
        bytes[0]! += 1;
      };
      return { bump, total: () => total };
    };
    const { mod } = fakeModule();
    const recorded = run();
    const recording = recordNewGame(mod, 7, "modern", { hostCalls: { bump: recorded.bump } });
    recording.host.bump!(new Uint8Array([1]));
    recording.host.bump!(new Uint8Array([1]));
    expect(recorded.total()).toBe(2);
    const log = JSON.parse(JSON.stringify(recording.log())) as { entries: unknown[] };
    expect(log.entries).toEqual([["host:bump", [{ u8: "AQ==" }], 2]]);
    const replayed = run();
    replayCommandLog(fakeModule().mod, log, roomy, { hostCalls: { bump: replayed.bump } });
    expect(replayed.total()).toBe(2);
  });

  it("hand each call its own copy of a typed array, so shared buffers record as they replay", () => {
    // Codex's case: one buffer passed twice.
    const bump = (on: LoggedEngine, a: Uint8Array, b: Uint8Array) => {
      a[0]! += 1;
      on.tick(b[0]!);
    };
    const recorded = fakeModule();
    const recording = recordNewGame(recorded.mod, 7, "modern", { hostCalls: { bump } });
    const shared = new Uint8Array([1]);
    recording.host.bump(shared, shared);
    expect(recorded.engine.tick).toHaveBeenCalledWith(1);
    expect(shared[0]).toBe(1);
    // Codex's second case: a Node Buffer, whose own slice shares memory.
    const buffer = Buffer.from([1]);
    recording.host.bump(buffer, buffer);
    expect(recorded.engine.tick).toHaveBeenLastCalledWith(1);
    expect(buffer[0]).toBe(1);
    const replayed = fakeModule();
    replayCommandLog(replayed.mod, JSON.parse(JSON.stringify(recording.log())), roomy, { hostCalls: { bump } });
    expect(replayed.engine.tick.mock.calls).toEqual(recorded.engine.tick.mock.calls);
  });

  it("run the calls they checked, even when the record changes after", () => {
    const { mod } = fakeModule();
    const first = vi.fn();
    const hostCalls: Record<string, (engine: LoggedEngine) => unknown> = { install: first };
    const recording = recordNewGame(mod, 7, "modern", { hostCalls });
    hostCalls.install = vi.fn();
    recording.host.install!();
    expect(first).toHaveBeenCalledOnce();
  });

  it("count toward the replay's calls", () => {
    const value = log([["host:install", ["{}"], 3]]);
    const hostCalls = { install: () => undefined };
    expect(parseCommandLog(value, { maxCalls: 3, maxMinutes: 0 }, { hostCalls }).entries).toHaveLength(1);
    expect(() => parseCommandLog(value, { maxCalls: 2, maxMinutes: 0 }, { hostCalls })).toThrow(/more than 2 calls/);
  });

  it("free the engine when one throws during a replay", () => {
    const { mod, engine } = fakeModule();
    const hostCalls = {
      install: () => {
        throw new Error("bad settings");
      },
    };
    expect(() => replayCommandLog(mod, log([["host:install", []]]), roomy, { hostCalls })).toThrow("bad settings");
    expect(engine.free).toHaveBeenCalled();
  });
});
