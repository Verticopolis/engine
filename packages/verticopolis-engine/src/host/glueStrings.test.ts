import { describe, expect, it } from "vitest";
import { refuseNonStringText } from "./glueStrings";

/** A glue fragment holding the helper as wasm-bindgen 0.2.129 writes it (the
 *  ASCII fast path, then the encoder for the rest), with a module stand-in
 *  that records every allocation. */
const GLUE = `
let WASM_VECTOR_LEN = 0;
const cachedTextEncoder = new TextEncoder();
const memory = new Uint8Array(64);
const calls = [];
function getUint8ArrayMemory0() { return memory; }
function malloc(len, align) { calls.push(["malloc", len]); return 8; }
function realloc(ptr, len, next, align) { calls.push(["realloc", len, next]); return ptr; }

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }
    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;
    const mem = getUint8ArrayMemory0();
    let offset = 0;
    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);
        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }
    WASM_VECTOR_LEN = offset;
    return ptr;
}
`;

type Pass = (arg: unknown) => { ptr: number; len: number };

/** Run `glue` and hand back a call through its helper, with the allocations
 *  the stand-in module saw. */
function load(glue: string): { pass: Pass; calls: unknown[][] } {
  return new Function(
    `${glue}\nreturn { calls, pass: (arg) => { const ptr = passStringToWasm0(arg, malloc, realloc); return { ptr, len: WASM_VECTOR_LEN }; } };`,
  )() as { pass: Pass; calls: unknown[][] };
}

describe("refuseNonStringText", () => {
  it("makes the helper refuse a number before it allocates anything", () => {
    const { pass, calls } = load(refuseNonStringText(GLUE, "glue.js"));
    expect(() => pass(5)).toThrow(new TypeError("expected a string argument, found number"));
    expect(calls).toEqual([]);
  });

  it("refuses the other values that are not strings too, a String object included", () => {
    const { pass, calls } = load(refuseNonStringText(GLUE, "glue.js"));
    for (const value of [true, 5n, {}, ["a"], null, undefined, new String("a")])
      expect(() => pass(value)).toThrow(TypeError);
    expect(calls).toEqual([]);
  });

  it("still copies a string, ASCII or not, as before", () => {
    const { pass } = load(refuseNonStringText(GLUE, "glue.js"));
    expect(pass("Corner suite")).toEqual({ ptr: 8, len: 12 });
    expect(pass("Café")).toEqual({ ptr: 8, len: 5 });
    expect(pass("")).toEqual({ ptr: 8, len: 0 });
  });

  it("checks every copy of the helper, whatever its index", () => {
    const two = `${GLUE}\n${GLUE.replace(/passStringToWasm0/g, "passStringToWasm1")}`;
    const out = refuseNonStringText(two, "glue.js");
    expect(out.match(/typeof arg !== "string"/g)).toHaveLength(2);
  });

  it("stops when the glue has no helper in the shape it expects", () => {
    expect(() => refuseNonStringText("function passStringToWasm0(value, malloc) {}", "pkg/glue.js")).toThrow(
      /pkg\/glue\.js has no passStringToWasm helper/,
    );
  });
});
