---
crate: patch
---
- A save carries `milestonesChecked: true`, and a load keeps such a save's
  `milestones` list as it is. A milestone met since the last daily check is
  granted and announced at the day's end, as it would have been without the
  reload, where the load used to grant it early and silently (#185). A save
  without the key (from an older engine, an import, or an edited save that
  drops it) still adopts every milestone already met, silently.
- The conformance runners compare a `reload` exactly again: a reload may no
  longer add a milestone. The fuzz corpus entry `reload-adopts-milestone`
  became `reload-keeps-the-daily-milestone-check`. A scenario that starts
  above one star still adopts that star's milestones at the start.
