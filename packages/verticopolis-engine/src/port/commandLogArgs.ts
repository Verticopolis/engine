/**
 * The arguments of a command log (#167): how the recorder writes each one,
 * how a replay reads it back, and which `tick` times a log may hold. Split
 * from `commandLog.ts`, which re-exports the public part.
 */

/**
 * One argument as the log writes it. Finite numbers other than -0, strings,
 * booleans and null are written as they are; anything JSON would change is
 * tagged: `{ "$": "nan" | "inf" | "-inf" | "-0" | "undefined" }`, and a
 * `Float64Array` or `Uint8Array` as its bytes in base64 (`{ "f64": ... }`,
 * `{ "u8": ... }`).
 */
export type LogArg =
  | number
  | string
  | boolean
  | null
  | { readonly $: "nan" | "inf" | "-inf" | "-0" | "undefined" }
  | { readonly f64: string }
  | { readonly u8: string };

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

/** An argument as the log writes it. The typed arrays a log holds are
 *  `Float64Array` and `Uint8Array`, the two the port's calls take; any other
 *  typed array, and a plain array, is refused. Typed arrays are copied, so a
 *  caller that reuses its buffer cannot change what was recorded, and a
 *  tagged argument is frozen, so no snapshot of the log can change it. */
export function encodeArg(value: unknown, call: string): LogArg {
  if (value === undefined) return UNDEFINED;
  if (value === null || typeof value === "string" || typeof value === "boolean") return value;
  if (typeof value === "number") {
    if (Number.isNaN(value)) return NAN;
    if (value === Infinity) return INF;
    if (value === -Infinity) return NEG_INF;
    if (Object.is(value, -0)) return NEG_ZERO;
    return value;
  }
  if (value instanceof Float64Array) {
    return Object.freeze({ f64: toBase64(new Uint8Array(value.buffer, value.byteOffset, value.byteLength)) });
  }
  if (value instanceof Uint8Array) return Object.freeze({ u8: toBase64(value) });
  throw new TypeError(`command log: ${call} took an argument a log cannot hold`);
}

const UNDEFINED: LogArg = Object.freeze({ $: "undefined" });
const NAN: LogArg = Object.freeze({ $: "nan" });
const INF: LogArg = Object.freeze({ $: "inf" });
const NEG_INF: LogArg = Object.freeze({ $: "-inf" });
const NEG_ZERO: LogArg = Object.freeze({ $: "-0" });
const TAGGED: Record<string, LogArg> = { nan: NAN, inf: INF, "-inf": NEG_INF, "-0": NEG_ZERO, undefined: UNDEFINED };
const TAGS: Record<string, unknown> = { nan: NaN, inf: Infinity, "-inf": -Infinity, "-0": -0, undefined };

/** An argument read once: a frozen copy as the log writes it, and the value
 *  the call takes. Throws on one the format does not have. */
export function readArg(arg: unknown): readonly [LogArg, unknown] {
  if (arg === null || typeof arg === "string" || typeof arg === "boolean") return [arg, arg];
  if (typeof arg === "number") {
    if (!Number.isFinite(arg)) throw new TypeError("command log: a bare number must be finite");
    return [arg, arg];
  }
  if (typeof arg === "object" && !Array.isArray(arg)) {
    const keys = Object.keys(arg);
    if (keys.length === 1) {
      const key = keys[0]!;
      const value = (arg as Record<string, unknown>)[key];
      if (typeof value === "string") {
        if (key === "$" && Object.hasOwn(TAGS, value)) return [TAGGED[value]!, TAGS[value]];
        if (key === "u8") return [Object.freeze({ u8: value }), fromBase64(value)];
        if (key === "f64") {
          const bytes = fromBase64(value);
          if (bytes.length % 8 !== 0) throw new TypeError("command log: an f64 argument is not whole doubles");
          return [Object.freeze({ f64: value }), new Float64Array(bytes.buffer, 0, bytes.length / 8)];
        }
      }
    }
  }
  throw new TypeError("command log: an argument is not one the format writes");
}

/**
 * An argument list read once: a frozen copy as the log writes it, and the
 * values the call takes. While every argument is a plain value the two are
 * the same frozen list, so a log of plain arguments makes one list per
 * entry. Throws on an argument the format does not have.
 */
export function readArgs(list: readonly unknown[]): {
  readonly args: readonly LogArg[];
  readonly decoded: readonly unknown[];
} {
  const length = list.length;
  const args: LogArg[] = [];
  let decoded: unknown[] | undefined;
  for (let i = 0; i < length; i++) {
    const arg = list[i];
    if (
      arg === null ||
      typeof arg === "string" ||
      typeof arg === "boolean" ||
      (typeof arg === "number" && Number.isFinite(arg))
    ) {
      args.push(arg);
      if (decoded !== undefined) decoded[i] = arg;
      continue;
    }
    const [written, value] = readArg(arg);
    args.push(written);
    decoded ??= args.slice(0, i);
    decoded[i] = value;
  }
  Object.freeze(args);
  return { args, decoded: decoded ?? args };
}

/** An argument as the call takes it; throws on one the format does not have. */
export function decodeArg(arg: unknown): unknown {
  return readArg(arg)[1];
}

/**
 * The game minutes a `tick` of `minutes` runs, which the recorder and the
 * replay both use, so a log holds no `tick` its replay refuses. The engine
 * steps while the time left is above zero, so a negative time, NaN, -0,
 * minus infinity or a missing argument runs no step and counts 0 (it still
 * refills a creative tower's funds, as every `tick` does, and replays as the
 * same call). Infinity
 * would step forever and is refused, and so is anything that is not a number.
 */
export function tickMinutes(minutes: unknown, where: string): number {
  if (minutes === undefined) return 0;
  if (typeof minutes !== "number") throw new TypeError(`${where} ticks a time that is not a number`);
  if (minutes === Infinity) throw new RangeError(`${where} ticks an endless time`);
  return minutes > 0 ? minutes : 0;
}
