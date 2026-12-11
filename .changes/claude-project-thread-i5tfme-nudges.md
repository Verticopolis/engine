---
crate: patch
---
- A save keeps the once-only notices a tower has already shown (a waste or
  parking shortfall, a stranded floor, a cut-off metro platform) as
  `nudged`, so a reloaded tower does not show one again and plays on as the
  tower that never reloaded. A save without the key loads as before.
- Engine: the conformance lock moved for the four scenarios that reload
  (`emergencies-off-modern`, `fixture-towerone-modern`,
  `hotel-exterminator-reload-modern`, `quarter-rentals-modern`). Each now
  hashes the same as the same scenario played without its reload.
