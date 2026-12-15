---
crate: minor
---
- a binding call that takes text now refuses a value that is not a string
  (a number, a boolean, an object, a `String` object) with a `TypeError`
  before it reaches the module's memory, and the instance keeps working. It
  used to trap with "memory access out of bounds" and leave the instance
  unusable (#192).
- `refuseNonStringText(glue, file)` in `@verticopolis/engine/host/glueStrings`
  puts the same check into glue a frontend's own wasm-bindgen run writes, for
  a frontend that builds its own module on the crate.
