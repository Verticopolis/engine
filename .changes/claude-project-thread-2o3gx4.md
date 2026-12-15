---
crate: patch
---
- a binding call that takes text now refuses a value that is not a string
  (a number, a boolean, an object) with a `TypeError` before it reaches the
  module's memory, and the instance keeps working. It used to trap with
  "memory access out of bounds" and leave the instance unusable (#192).
