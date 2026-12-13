import type { EnginePort } from "./enginePort.ts";
import { encodeArg, readArgs, tickMinutes, type LogArg } from "./commandLogArgs.ts";
import { PORT_CALLS } from "./commandLogCalls.ts";

export { decodeArg, encodeArg, tickMinutes, type LogArg } from "./commandLogArgs.ts";
export { PORT_CALLS } from "./commandLogCalls.ts";

/**
 * A game as a command log (#167): where it started and every call that can
 * change the simulation, in order, so it plays back to the same tower on
 * another host. `recordNewGame` founds a game and hands back a port that
 * writes the log as the frontend calls it, so no call can be left out;
 * `replayCommandLog` plays a log on a fresh engine, within the limits its
 * caller sets, and answers its `stateDigest` and `crowdDigest`. The format and the replay contract are in `docs/engine.md`,
 * "Command logs".
 *
 * A log holds no wall-clock time, device or player data: only the seed, the
 * mode and the calls' own arguments. The engine reads no clock or date of the
 * host, so these are every input the simulation has.
 */

/** The version of the log format this build writes and reads. */
export const COMMAND_LOG_FORMAT = 1;

/** How a recorded game starts: a new game, as `Engine.newGame` founds it.
 *  A save or a file the frontend loads afterwards is a call in the log. */
export interface CommandLogStart {
  readonly newGame: { readonly seed: number; readonly mode: string };
}

/** One call: the port method (or `host:<name>` for a host call), its
 *  arguments and, when the same call came more than once in a row, how many
 *  times (2 or more). */
export type LogEntry = readonly [call: string, args: readonly LogArg[], times?: number];

/** A recorded game. `engine` is the engine's identity record
 *  (`engineIdentity()`: the crate version, the save, frame and catalog
 *  versions, the catalog digests and the conformance lock's digest, with no
 *  build hash, so two builds share it when those all match); a log plays
 *  back only on an engine with the same identity. */
export interface CommandLog {
  readonly format: typeof COMMAND_LOG_FORMAT;
  readonly engine: string;
  readonly start: CommandLogStart;
  readonly entries: readonly LogEntry[];
}

/** The engine instance a log plays on: a port that can also say its
 *  digests and be freed. `Engine.newGame` answers one. */
export type LoggedEngine = EnginePort & { stateDigest(): string; crowdDigest(): string; free(): void };

/** What recording and replay need from the loaded package. */
export interface CommandLogModule {
  Engine: { newGame(seed: number, mode: string): LoggedEngine };
  engineIdentity?: () => string;
}

const isRecorded = (call: string): boolean =>
  Object.hasOwn(PORT_CALLS, call) && PORT_CALLS[call as keyof EnginePort] === "record";

/**
 * A frontend's own calls (#178), by name: functions that change the game
 * through the real engine, such as the exports of a module built on the
 * engine crate that act through the ruleset hooks. Each takes the engine
 * the game runs on, then the arguments the frontend passed, which the log
 * holds as it holds a port call's. The same names and functions go to
 * `recordNewGame` and to `replayCommandLog`, and the names to
 * `parseCommandLog`.
 *
 * A host call must act only through the engine it is handed and its
 * arguments, the same way on every run, or a replay reaches another game.
 * On a replay its arguments are the log's, so it checks them as untrusted.
 * The limits count it as one call and no game minutes, so it bounds any
 * game time or work it runs itself. A call that throws is in the log and
 * throws again when the log replays, so the log never replays: answer a
 * refusal and leave the game as it was instead of throwing. A host call
 * runs to its end before it answers: a replay runs the next entry as soon
 * as it returns, so an async function is refused, and a call that answers
 * a promise throws.
 */
export type HostCalls = Readonly<Record<string, (engine: LoggedEngine, ...args: never[]) => unknown>>;

/** What recording and reading a log may name besides the port's calls. */
export interface CommandLogOptions {
  /** The frontend's own calls; a log names each as `host:<name>`. */
  readonly hostCalls?: HostCalls;
}

/** The prefix of a host call's entry: `["host:<name>", args]`. */
export const HOST_CALL_PREFIX = "host:";

const AsyncFunction = Object.getPrototypeOf(async () => undefined).constructor as unknown;

/** Checks `options.hostCalls` and answers a frozen copy with no prototype
 *  (none when it is left out), each value read once, so the calls checked
 *  are the calls run: a record of functions that are not async, each with
 *  a name that is not empty. */
function hostCallsOf(options: CommandLogOptions | undefined): HostCalls {
  const calls = options?.hostCalls;
  const copy: Record<string, HostCalls[string]> = Object.create(null) as Record<string, HostCalls[string]>;
  if (calls === undefined) return Object.freeze(copy);
  if (typeof calls !== "object" || calls === null || Array.isArray(calls)) {
    throw new TypeError("command log: the host calls are not a record of functions");
  }
  for (const [name, call] of Object.entries(calls)) {
    if (name === "" || typeof call !== "function") {
      throw new TypeError(`command log: host call ${JSON.stringify(name)} is not a named function`);
    }
    if (call instanceof (AsyncFunction as FunctionConstructor)) {
      throw new TypeError(`command log: host call ${JSON.stringify(name)} is async; a host call runs to its end`);
    }
    copy[name] = call;
  }
  return Object.freeze(copy);
}

/** `args` with each typed array copied, so a call that writes to one leaves
 *  the next repeat's arguments as the log holds them, and two that share a
 *  buffer while recording are apart, as they are in the log. */
const freshArgs = (args: readonly unknown[]): unknown[] => args.map(freshArg);

/** A new array of the base type, since a subclass's own slice (Node's Buffer)
 *  may share memory with the argument. */
function freshArg(arg: unknown): unknown {
  if (arg instanceof Uint8Array) return new Uint8Array(arg);
  if (arg instanceof Float64Array) return new Float64Array(arg);
  return arg;
}

/** `answer`, once it is clear that host call `call` ran to its end: one that
 *  answers a promise may still be changing the game after it returns. */
function ranToEnd(call: string, answer: unknown): unknown {
  const then = (answer as { then?: unknown } | null | undefined)?.then;
  if ((typeof answer === "object" || typeof answer === "function") && typeof then === "function") {
    throw new TypeError(`command log: ${call} answered a promise; a host call runs to its end`);
  }
  return answer;
}

/** The host call an entry names, when it names one `hostCalls` has. */
function hostCallOf(
  call: string,
  hostCalls: HostCalls,
): ((engine: LoggedEngine, ...args: never[]) => unknown) | undefined {
  if (!call.startsWith(HOST_CALL_PREFIX)) return undefined;
  const name = call.slice(HOST_CALL_PREFIX.length);
  return Object.hasOwn(hostCalls, name) ? hostCalls[name] : undefined;
}

const isUint32 = (value: unknown): value is number =>
  typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 0xffffffff;

/** A game being recorded: its port, which the frontend uses in place of the
 *  engine's, its host calls, and the log so far. */
export interface PortRecording {
  readonly port: LoggedEngine;
  /** Each host call given to `recordNewGame`, by name: it writes
   *  `["host:<name>", args]` to the log, then runs the call on the engine
   *  with `args` and answers what it answers. */
  readonly host: Readonly<Record<string, (...args: unknown[]) => unknown>>;
  /** The log as it stands; a snapshot, so later calls do not change it. */
  log(): CommandLog;
}

/**
 * Founds a new game and records it. Every recorded call is written before it
 * reaches the engine, so a call that traps is in the log too, and a run of
 * the same call is written once with its count. Reads pass straight through.
 * The port has only the methods `PORT_CALLS` lists (and `stateDigest`,
 * `crowdDigest` and `free`), so nothing reaches the engine unrecorded. Throws
 * when the package cannot say its identity, or when `seed` is not a whole
 * number from 0 to 4294967295 (the engine would wrap it, and the log could
 * not replay it). The port's `tick` throws, before the log or the engine sees
 * it, on a time `tickMinutes` refuses, so every recorded log can replay.
 * `options.hostCalls` names the frontend's own calls (#178): `host` runs
 * them on the engine, recorded in order with the port's, and they are the
 * only way to the engine besides the port.
 */
export function recordNewGame(
  mod: CommandLogModule,
  seed: number,
  mode: string,
  options?: CommandLogOptions,
): PortRecording {
  if (typeof mod.engineIdentity !== "function") {
    throw new Error("command log: this engine package cannot say its identity, so it cannot record");
  }
  if (!isUint32(seed)) {
    throw new RangeError("command log: the seed must be a whole number from 0 to 4294967295, so a log can replay it");
  }
  const hostCalls = hostCallsOf(options);
  const engine = mod.engineIdentity();
  const start: CommandLogStart = Object.freeze({ newGame: Object.freeze({ seed, mode }) });
  const target = mod.Engine.newGame(seed, mode);
  const entries: [string, LogArg[], number][] = [];
  let lastKey = "";
  const write = (call: string, args: readonly unknown[]): void => {
    const encoded = args.map((arg) => encodeArg(arg, call));
    const key = JSON.stringify([call, encoded]);
    const last = entries[entries.length - 1];
    if (last !== undefined && key === lastKey) last[2] += 1;
    else entries.push([call, encoded, 1]);
    lastKey = key;
  };
  const wrapped: Record<string, unknown> = {
    stateDigest: () => target.stateDigest(),
    crowdDigest: () => target.crowdDigest(),
    free: () => target.free(),
  };
  const methods = target as unknown as Record<string, ((...args: unknown[]) => unknown) | undefined>;
  for (const [call, use] of Object.entries(PORT_CALLS)) {
    const method = methods[call];
    if (typeof method !== "function") continue;
    if (use === "read") {
      wrapped[call] = method.bind(target);
      continue;
    }
    wrapped[call] = (...args: unknown[]) => {
      if (call === "tick") tickMinutes(args[0], "command log: the port");
      write(call, args);
      return method.apply(target, args);
    };
  }
  const host: Record<string, (...args: unknown[]) => unknown> = Object.create(null) as Record<
    string,
    (...args: unknown[]) => unknown
  >;
  for (const [name, run] of Object.entries(hostCalls)) {
    const call = `${HOST_CALL_PREFIX}${name}`;
    const runOn = run as (engine: LoggedEngine, ...args: unknown[]) => unknown;
    host[name] = (...args: unknown[]) => {
      write(call, args);
      // The call gets its own copy of each typed array, as a replay's does,
      // so two arguments that share a buffer run as the log replays them.
      return ranToEnd(call, runOn(target, ...freshArgs(args)));
    };
  }
  return {
    port: wrapped as unknown as LoggedEngine,
    host: Object.freeze(host),
    log: () => ({
      format: COMMAND_LOG_FORMAT,
      engine,
      start,
      entries: entries.map(([call, args, times]) => (times > 1 ? [call, [...args], times] : [call, [...args]])),
    }),
  };
}

/**
 * The most game minutes one `advance` call can run: the engine caps the
 * minutes it carries between frames at `MAX_CATCHUP_MINUTES` (30), and a
 * call runs no more than it carries.
 */
export const ADVANCE_MAX_MINUTES = 30;

/**
 * How much a log may ask of the engine. A log from an untrusted source can
 * ask for any number of calls and any amount of game time, and the engine
 * runs what it is asked (`tick` steps every minute it is given), so the
 * caller sets both; there is no default. Each must be a finite number, 0 or
 * more.
 */
export interface ReplayLimits {
  /** The calls, each repeat counted. */
  readonly maxCalls: number;
  /** The game minutes the log can run at most: each `tick`'s minutes, and
   *  `ADVANCE_MAX_MINUTES` for each `advance` that steps (its `step` is not
   *  `false`). */
  readonly maxMinutes: number;
}

const checkLimit = (name: string, value: unknown): number => {
  if (typeof value !== "number" || !Number.isFinite(value) || value < 0) {
    throw new RangeError(`command log: ${name} must be a finite number, 0 or more`);
  }
  return value;
};

/** The game minutes one call can run at most, from its decoded arguments;
 *  throws on a `tick` that `tickMinutes` refuses. */
function callMinutes(call: string, args: readonly unknown[], where: string): number {
  if (call === "tick") return tickMinutes(args[0], where);
  if (call === "advance") return args[4] === false ? 0 : ADVANCE_MAX_MINUTES;
  return 0;
}

/** A log read once: a frozen copy as it was checked and, for a replay, each
 *  entry's call, decoded arguments and count, which is what the replay plays. */
interface ReadLog {
  readonly log: CommandLog;
  readonly calls: readonly (readonly [call: string, args: readonly unknown[], times: number])[];
}

/** Reads every value of `value` once, checks it, and copies what it read, in
 *  one pass over the entries. `calls` is built only when `forReplay` is set,
 *  so a check makes only the copy it answers. A `host:` entry must name one
 *  of `hostCalls`. */
function readCommandLog(value: unknown, limits: ReplayLimits, hostCalls: HostCalls, forReplay: boolean): ReadLog {
  const maxCalls = checkLimit("maxCalls", limits?.maxCalls);
  const maxMinutes = checkLimit("maxMinutes", limits?.maxMinutes);
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new TypeError("command log: not an object");
  }
  const { format, engine, start, entries } = value as Partial<CommandLog>;
  if (format !== COMMAND_LOG_FORMAT) throw new TypeError(`command log: format ${String(format)} is not 1`);
  if (typeof engine !== "string" || engine === "") throw new TypeError("command log: no engine identity");
  const game = (start as Partial<CommandLogStart> | undefined)?.newGame;
  const seed: unknown = typeof game === "object" && game !== null ? game.seed : undefined;
  const mode: unknown = typeof game === "object" && game !== null ? game.mode : undefined;
  if (!isUint32(seed) || typeof mode !== "string") {
    throw new TypeError("command log: the start is not a new game with a whole seed and a mode");
  }
  if (!Array.isArray(entries)) throw new TypeError("command log: entries is not a list");
  const list = entries as readonly unknown[];
  const length = list.length;
  const logged: LogEntry[] = [];
  const calls: [string, readonly unknown[], number][] = [];
  let total = 0;
  let minutes = 0;
  for (let index = 0; index < length; index++) {
    const where = `command log: entry ${index + 1}`;
    const item: unknown = list[index];
    const size = Array.isArray(item) ? (item as unknown[]).length : 0;
    if (size < 2 || size > 3) throw new TypeError(`${where} is malformed`);
    const entry = item as readonly unknown[];
    const call = entry[0];
    if (typeof call !== "string" || !(isRecorded(call) || hostCallOf(call, hostCalls) !== undefined)) {
      throw new TypeError(`${where} calls ${String(call)}, which a log does not carry`);
    }
    const argList = entry[1];
    if (!Array.isArray(argList)) throw new TypeError(`${where} has no argument list`);
    const { args, decoded } = readArgs(argList);
    const times = size === 3 ? entry[2] : 1;
    if (!Number.isSafeInteger(times) || (times as number) < 1 || (size === 3 && times === 1)) {
      throw new TypeError(`${where} repeats a number of times that is not a whole number above 1`);
    }
    const count = times as number;
    total += count;
    if (total > maxCalls) throw new RangeError(`command log: more than ${maxCalls} calls`);
    minutes += callMinutes(call, decoded, where) * count;
    if (minutes > maxMinutes) throw new RangeError(`command log: more than ${maxMinutes} game minutes`);
    logged.push(Object.freeze(size === 3 ? [call, args, count] : [call, args]));
    if (forReplay) calls.push([call, decoded, count]);
  }
  const log: CommandLog = Object.freeze({
    format: COMMAND_LOG_FORMAT,
    engine,
    start: Object.freeze({ newGame: Object.freeze({ seed, mode }) }),
    entries: Object.freeze(logged),
  });
  return { log, calls };
}

/**
 * Reads a log from untrusted JSON: the format, the start and every entry are
 * checked, each call must be one the port records or a host call
 * `options.hostCalls` names, each `tick` must ask for
 * a time `tickMinutes` takes, and the calls and game minutes, counted with
 * their repeats (host calls included), must not pass `limits`. Answers a
 * frozen copy of what it read, so a check and a later use cannot see
 * different values. Throws with the reason.
 */
export function parseCommandLog(value: unknown, limits: ReplayLimits, options?: CommandLogOptions): CommandLog {
  return readCommandLog(value, limits, hostCallsOf(options), false).log;
}

/**
 * Plays a log on a fresh engine from `mod` and answers the engine and its
 * `stateDigest` and `crowdDigest` (the state digest leaves the crowd out, so
 * a check compares both); the caller frees the engine. Refuses, before
 * anything runs, a log `parseCommandLog` refuses under `limits` or one an
 * engine with another identity wrote: a log plays back to the same digests
 * only on an engine with the identity that wrote it. It plays the values it
 * checked, read once, so a log whose values change between reads (a getter
 * or a Proxy) cannot pass the check with one call and play another. A
 * `host:` entry runs through `options.hostCalls` with the replay's engine;
 * a log naming a host call it is not given is refused before anything runs.
 */
export function replayCommandLog(
  mod: CommandLogModule,
  value: unknown,
  limits: ReplayLimits,
  options?: CommandLogOptions,
): { readonly engine: LoggedEngine; readonly digest: string; readonly crowdDigest: string } {
  const hostCalls = hostCallsOf(options);
  const { log, calls } = readCommandLog(value, limits, hostCalls, true);
  const identity = typeof mod.engineIdentity === "function" ? mod.engineIdentity() : undefined;
  if (identity !== log.engine) {
    throw new Error("command log: it was written by another engine than this one, so it cannot play back here");
  }
  const engine = mod.Engine.newGame(log.start.newGame.seed, log.start.newGame.mode);
  try {
    const methods = engine as unknown as Record<string, (...args: unknown[]) => unknown>;
    for (const [call, args, times] of calls) {
      const host = hostCallOf(call, hostCalls) as ((on: LoggedEngine, ...rest: unknown[]) => unknown) | undefined;
      if (host !== undefined) {
        // A host call is the frontend's own code and may write to a buffer
        // it is handed, so each repeat gets its own copy of the log's.
        const typed = args.some((arg) => arg instanceof Uint8Array || arg instanceof Float64Array);
        for (let i = 0; i < times; i++) ranToEnd(call, host(engine, ...(typed ? freshArgs(args) : args)));
        continue;
      }
      const method = methods[call];
      if (typeof method !== "function") throw new TypeError(`command log: this engine has no ${call}`);
      for (let i = 0; i < times; i++) method.apply(engine, args as unknown[]);
    }
    return { engine, digest: engine.stateDigest(), crowdDigest: engine.crowdDigest() };
  } catch (error) {
    engine.free();
    throw error;
  }
}
