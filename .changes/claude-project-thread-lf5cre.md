---
crate: minor
---
- `port/unitFacts` decodes a room's `unitFacts` record into named facts
  (`UnitFactsReader.read(id)`: the access and No Rate lines, a long walk, the
  lobby block, the main gripe with the roomiest elevator, why an empty room
  won't lease, a notice and the amenity helping it), so a frontend words the
  room card's problem lines without its own slot decoding.
- `port/recyclingPort` adds `recyclingCardOf`, which names the four numbers
  of a `recyclingCard()` read.
