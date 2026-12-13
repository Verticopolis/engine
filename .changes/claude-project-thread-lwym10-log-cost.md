---
crate: patch
---
- `parseCommandLog` checks a long log about as fast as 1.69.0 did again: it
  reads each entry in one pass, keeps one argument list for an entry whose
  arguments are all plain values, and builds the list a replay plays only
  for `replayCommandLog`. A 30,000-entry log went from about 48 ms to about
  9 ms. What it accepts, refuses and answers is unchanged.
