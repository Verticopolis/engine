import type { EnginePort } from "./enginePort.ts";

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

/**
 * One argument as the log writes it. Finite numbers other than -0, strings,
 * booleans and null are written as they are; anything JSON would change is
 * tagged: `{ "$": "nan" | "inf" | "-inf" | "-0" | "undefined" }`, and typed
 * arrays as their bytes in base64 (`{ "f64": ... }`, `{ "u8": ... }`).
 */
export type LogArg =
  | number
  | string
  | boolean
  | null
  | { readonly $: "nan" | "inf" | "-inf" | "-0" | "undefined" }
  | { readonly f64: string }
  | { readonly u8: string };

/** One call: the port method, its arguments and, when the same call came
 *  more than once in a row, how many times (2 or more). */
export type LogEntry = readonly [call: string, args: readonly LogArg[], times?: number];

/** A recorded game. `engine` is the engine's identity record
 *  (`engineIdentity()`); a log plays back only on the engine that wrote it. */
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

/**
 * Every port method, and whether a log carries it. `record` is every call
 * that can change the tower, its clock, its undo history or what it loads;
 * `read` changes none of them and is left out, including the reads that only
 * keep a cache, the event drain and the people window, which change what the
 * frontend is told and never the tower. A read that did change the tower
 * would make a replay miss the recorded digest, so the mistake shows as a
 * refused log, never as a wrong one accepted. A method added to the port
 * fails the typecheck until it is placed here.
 */
export const PORT_CALLS: { readonly [K in keyof EnginePort]-?: "record" | "read" } = {
  // Lifecycle.
  tick: "record",
  advance: "record",
  serialize: "read",
  saveBytes: "read",
  loadSave: "record",
  restore: "record",
  foundTower: "record",
  generation: "read",
  undoSignature: "read",
  undoCapture: "record",
  undoCommit: "record",
  undoDiscard: "record",
  undoClear: "record",
  undo: "record",
  redo: "record",
  undoNotice: "read",
  undoDepths: "read",
  drainEvents: "read",
  eventText: "read",
  setBackdrop: "record",
  // The view.
  viewLayout: "read",
  viewStructure: "read",
  viewFrame: "read",
  setPeopleWindow: "read",
  unitMetaChanged: "read",
  unitLabel: "read",
  unitSubtype: "read",
  towerName: "read",
  lastReason: "read",
  logAfter: "read",
  logText: "read",
  view: "read",
  pendingChoice: "read",
  bombSearch: "read",
  fireResponse: "read",
  // Commands.
  buildAt: "record",
  paintTiles: "record",
  setLobbyHeight: "record",
  buildShaft: "record",
  demolish: "record",
  demolishTile: "record",
  changeCars: "record",
  startExtend: "record",
  stopExtend: "record",
  extendShaft: "record",
  markStop: "record",
  expressStops: "record",
  dropStops: "record",
  scheduleShaft: "record",
  labelUnit: "record",
  stepRent: "record",
  noRate: "record",
  setRent: "record",
  rentBatch: "record",
  setFilm: "record",
  changeFilm: "record",
  setTicketPrice: "record",
  rerollUnit: "record",
  bookExterminator: "record",
  callFireRescue: "record",
  callInRansom: "record",
  answerChoice: "record",
  chooseAutoBridge: "record",
  flipAutoBridge: "record",
  nameTower: "record",
  setCamera: "record",
  logLine: "record",
  // Queries.
  quoteBuild: "read",
  lobbyRise: "read",
  walkwayTop: "read",
  quoteShaft: "read",
  quoteRentBatch: "read",
  shaftSchedule: "read",
  autoTuneProposal: "read",
  scheduleFacts: "read",
  schedulePreset: "read",
  founder: "read",
  creative: "read",
  setCreative: "record",
  emergencies: "read",
  setEmergencies: "record",
  statsStrip: "read",
  hotspot: "read",
  onboarding: "read",
  autoBridge: "read",
  evaluatedTower: "read",
  heatCells: "read",
  crewCoverage: "read",
  unitCard: "read",
  shaftCard: "read",
  personCard: "read",
  statsSheet: "read",
  unitFacts: "read",
  serviceDiagnostics: "read",
  roomTiers: "read",
  // Files.
  loadVctower: "record",
  exportVctower: "read",
  loadVctowerBytes: "record",
  exportVctowerBytes: "read",
  loadTdt: "record",
  tdtNote: "read",
  tdtTowerName: "read",
  adoptTdt: "record",
  lastRefusalCode: "read",
  tdtExport: "read",
  tdtFile: "read",
  tdtFilename: "read",
  prepareTdt: "read",
  // The renderer's reads, recycling, sky bridges and traffic.
  congestion: "read",
  queueView: "read",
  parkingSet: "read",
  parkingUsage: "read",
  recyclingFill: "read",
  lobbyHeights: "read",
  positionReachable: "read",
  recyclingCapacity: "read",
  recyclingDemandMet: "read",
  recyclingCard: "read",
  buildSkyBridge: "record",
  restyleSkyBridge: "record",
  skyBridgeLooks: "read",
  quoteSkyBridge: "read",
  floorCongestion: "read",
  congestionCause: "read",
  queueLine: "read",
};

const isRecorded = (call: string): boolean =>
  Object.hasOwn(PORT_CALLS, call) && PORT_CALLS[call as keyof EnginePort] === "record";

const toBase64 = (bytes: Uint8Array): string => {
  let text = "";
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
};

const fromBase64 = (text: string): Uint8Array => {
  const binary = atob(text);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) bytes[i] = binary.charCodeAt(i);
  return bytes;
};

/** An argument as the log writes it. Typed arrays are copied, so a caller
 *  that reuses its buffer cannot change what was recorded. */
export function encodeArg(value: unknown, call: string): LogArg {
  if (value === undefined) return { $: "undefined" };
  if (value === null || typeof value === "string" || typeof value === "boolean") return value;
  if (typeof value === "number") {
    if (Number.isNaN(value)) return { $: "nan" };
    if (value === Infinity) return { $: "inf" };
    if (value === -Infinity) return { $: "-inf" };
    if (Object.is(value, -0)) return { $: "-0" };
    return value;
  }
  if (value instanceof Float64Array) {
    return { f64: toBase64(new Uint8Array(value.buffer, value.byteOffset, value.byteLength)) };
  }
  if (value instanceof Uint8Array) return { u8: toBase64(value) };
  throw new TypeError(`command log: ${call} took an argument a log cannot hold`);
}

const TAGS: Record<string, unknown> = { nan: NaN, inf: Infinity, "-inf": -Infinity, "-0": -0, undefined };

/** An argument as the call takes it; throws on one the format does not have. */
export function decodeArg(arg: unknown): unknown {
  if (arg === null || typeof arg === "string" || typeof arg === "boolean") return arg;
  if (typeof arg === "number") {
    if (!Number.isFinite(arg)) throw new TypeError("command log: a bare number must be finite");
    return arg;
  }
  if (typeof arg === "object" && !Array.isArray(arg)) {
    const keys = Object.keys(arg);
    const value = (arg as Record<string, unknown>)[keys[0]!];
    if (keys.length === 1 && keys[0] === "$" && typeof value === "string" && Object.hasOwn(TAGS, value)) {
      return TAGS[value];
    }
    if (keys.length === 1 && keys[0] === "u8" && typeof value === "string") return fromBase64(value);
    if (keys.length === 1 && keys[0] === "f64" && typeof value === "string") {
      const bytes = fromBase64(value);
      if (bytes.length % 8 !== 0) throw new TypeError("command log: an f64 argument is not whole doubles");
      return new Float64Array(bytes.buffer, 0, bytes.length / 8);
    }
  }
  throw new TypeError("command log: an argument is not one the format writes");
}

const isUint32 = (value: unknown): value is number =>
  typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 0xffffffff;

/** A game being recorded: its port, which the frontend uses in place of the
 *  engine's, and the log so far. */
export interface PortRecording {
  readonly port: LoggedEngine;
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
 * not replay it).
 */
export function recordNewGame(mod: CommandLogModule, seed: number, mode: string): PortRecording {
  if (typeof mod.engineIdentity !== "function") {
    throw new Error("command log: this engine package cannot say its identity, so it cannot record");
  }
  if (!isUint32(seed)) {
    throw new RangeError("command log: the seed must be a whole number from 0 to 4294967295, so a log can replay it");
  }
  const engine = mod.engineIdentity();
  const start: CommandLogStart = { newGame: { seed, mode } };
  const target = mod.Engine.newGame(seed, mode);
  const entries: [string, LogArg[], number][] = [];
  let lastKey = "";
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
      const encoded = args.map((arg) => encodeArg(arg, call));
      const key = JSON.stringify([call, encoded]);
      const last = entries[entries.length - 1];
      if (last !== undefined && key === lastKey) last[2] += 1;
      else entries.push([call, encoded, 1]);
      lastKey = key;
      return method.apply(target, args);
    };
  }
  return {
    port: wrapped as unknown as LoggedEngine,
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
 *  throws on a `tick` whose minutes are not a finite number, 0 or more. */
function callMinutes(call: string, args: readonly unknown[], where: string): number {
  if (call === "tick") {
    const minutes = args[0];
    if (typeof minutes !== "number" || !Number.isFinite(minutes) || minutes < 0) {
      throw new RangeError(`${where} ticks a time that is not a finite number of minutes, 0 or more`);
    }
    return minutes;
  }
  if (call === "advance") return args[4] === false ? 0 : ADVANCE_MAX_MINUTES;
  return 0;
}

/**
 * Reads a log from untrusted JSON: the format, the start and every entry are
 * checked, each call must be one the port records, each `tick` must ask for
 * a finite number of minutes, 0 or more, and the calls and game minutes,
 * counted with their repeats, must not pass `limits`. Throws with the reason.
 */
export function parseCommandLog(value: unknown, limits: ReplayLimits): CommandLog {
  const maxCalls = checkLimit("maxCalls", limits?.maxCalls);
  const maxMinutes = checkLimit("maxMinutes", limits?.maxMinutes);
  const log = value as Partial<CommandLog> | null;
  if (typeof log !== "object" || log === null || Array.isArray(log)) throw new TypeError("command log: not an object");
  if (log.format !== COMMAND_LOG_FORMAT) throw new TypeError(`command log: format ${String(log.format)} is not 1`);
  if (typeof log.engine !== "string" || log.engine === "") throw new TypeError("command log: no engine identity");
  const game = (log.start as Partial<CommandLogStart> | undefined)?.newGame;
  if (typeof game !== "object" || game === null || !isUint32(game.seed) || typeof game.mode !== "string") {
    throw new TypeError("command log: the start is not a new game with a whole seed and a mode");
  }
  if (!Array.isArray(log.entries)) throw new TypeError("command log: entries is not a list");
  let calls = 0;
  let minutes = 0;
  log.entries.forEach((entry: unknown, index) => {
    const where = `command log: entry ${index + 1}`;
    if (!Array.isArray(entry) || entry.length < 2 || entry.length > 3) throw new TypeError(`${where} is malformed`);
    const [call, args, times = 1] = entry as [unknown, unknown, unknown];
    if (typeof call !== "string" || !isRecorded(call)) {
      throw new TypeError(`${where} calls ${String(call)}, which a log does not carry`);
    }
    if (!Array.isArray(args)) throw new TypeError(`${where} has no argument list`);
    const decoded = args.map(decodeArg);
    if (!Number.isSafeInteger(times) || (times as number) < 1 || (entry.length === 3 && times === 1)) {
      throw new TypeError(`${where} repeats a number of times that is not a whole number above 1`);
    }
    calls += times as number;
    if (calls > maxCalls) throw new RangeError(`command log: more than ${maxCalls} calls`);
    minutes += callMinutes(call, decoded, where) * (times as number);
    if (minutes > maxMinutes) throw new RangeError(`command log: more than ${maxMinutes} game minutes`);
  });
  return log as CommandLog;
}

/**
 * Plays a log on a fresh engine from `mod` and answers the engine and its
 * `stateDigest` and `crowdDigest` (the state digest leaves the crowd out, so
 * a check compares both); the caller frees the engine. Refuses, before
 * anything runs, a log `parseCommandLog` refuses under `limits` or one an
 * engine with another identity wrote: a log plays back to the same digests
 * only on the engine that wrote it.
 */
export function replayCommandLog(
  mod: CommandLogModule,
  value: unknown,
  limits: ReplayLimits,
): { readonly engine: LoggedEngine; readonly digest: string; readonly crowdDigest: string } {
  const log = parseCommandLog(value, limits);
  const identity = typeof mod.engineIdentity === "function" ? mod.engineIdentity() : undefined;
  if (identity !== log.engine) {
    throw new Error("command log: it was written by another engine than this one, so it cannot play back here");
  }
  const engine = mod.Engine.newGame(log.start.newGame.seed, log.start.newGame.mode);
  try {
    const methods = engine as unknown as Record<string, (...args: unknown[]) => unknown>;
    for (const [call, args, times = 1] of log.entries) {
      const method = methods[call];
      if (typeof method !== "function") throw new TypeError(`command log: this engine has no ${call}`);
      const decoded = args.map(decodeArg);
      for (let i = 0; i < times; i++) method.apply(engine, decoded);
    }
    return { engine, digest: engine.stateDigest(), crowdDigest: engine.crowdDigest() };
  } catch (error) {
    engine.free();
    throw error;
  }
}
