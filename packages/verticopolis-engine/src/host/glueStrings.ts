/**
 * The check wasm-bindgen's glue leaves out of a release build: that a text
 * argument is a string before it is copied into the engine's memory (#192).
 *
 * Every text argument a binding call takes (`&str`, `String`, and
 * `Option<String>` when it is not null or undefined) reaches the module
 * through one helper in the glue, `passStringToWasm0`. Without the check, a
 * number there has no `length`, the helper asks the module to allocate and
 * resize with undefined sizes, and the module traps with "memory access out
 * of bounds", which leaves the instance unusable. With it, the call throws a
 * plain `TypeError` before anything reaches the module, and the instance
 * keeps working. wasm-bindgen's own debug build has the same check, but that
 * build also adds other checks and wrappers the shipped glue does not want.
 *
 * `scripts/wasm-build.ts` runs it on every glue the engine's packages carry.
 * A frontend that builds its own module on the engine crate runs
 * wasm-bindgen itself, so it runs this on that glue too
 * (`@verticopolis/engine/host/glueStrings`).
 */

/** The helper's opening line as wasm-bindgen writes it, whatever its index. */
const HELPER = /function (passStringToWasm\d+)\(arg, malloc, realloc\) \{/g;

/** The statement put at the top of the helper. */
const CHECK = 'if (typeof arg !== "string") throw new TypeError("expected a string argument, found " + typeof arg);';

/**
 * `glue` with the string check at the top of each copy of the helper. Throws
 * when the glue has no such helper, so a wasm-bindgen that renames it or
 * changes its parameters stops the build instead of shipping glue without
 * the check. `file` names the glue in that error.
 */
export function refuseNonStringText(glue: string, file: string): string {
  let found = 0;
  const out = glue.replace(HELPER, (line) => {
    found++;
    return `${line}\n    ${CHECK}`;
  });
  if (found === 0)
    throw new Error(
      `${file} has no passStringToWasm helper in the shape host/glueStrings.ts expects; update it for this wasm-bindgen`,
    );
  return out;
}
