//! Closing a room for a while, and reopening it.
//!
//! A closed room stands and keeps its tenant (an office's company, a
//! home's household, a shop's lease), but it is not in use: it earns
//! nothing, nobody works, lives, stays or shops in it, the population does
//! not count it, and its tenant's satisfaction is neither read nor changed,
//! so nobody moves out because of the closure. The engine never closes a
//! room on its own: a frontend or a ruleset does, and reopens it when it
//! chooses.
//!
//! A closed room's state is [`UnitState::Closed`], and the state it
//! reopens to waits in [`Extras::reopens_as`]. Every rule that asks a
//! unit's state (the predicates
//! [`Unit::is_operational`], [`Unit::is_present`], [`Unit::is_tenanted`]
//! and [`Unit::is_dormant`] among them) finds it out of use with no read
//! beyond the state it already makes, so a tower with no closed room steps
//! and draws exactly as fast as before. A frame and the panels name it
//! `closed`; the save names the state it reopens to
//! ([`Unit::shown_state`]) and adds `closed: true`.
//!
//! [`Extras::reopens_as`]: crate::tower::Extras::reopens_as
//! [`Unit::is_operational`]: crate::tower::Unit::is_operational
//! [`Unit::is_present`]: crate::tower::Unit::is_present
//! [`Unit::is_tenanted`]: crate::tower::Unit::is_tenanted
//! [`Unit::is_dormant`]: crate::tower::Unit::is_dormant
//! [`Unit::shown_state`]: crate::tower::Unit::shown_state

use crate::facilities::Kind;
use crate::sim::Simulation;
use crate::tower::UnitState;

/// Whether a room of `kind` in `state` can close: a room that is built,
/// not burning or burned out, not closed already, and not asleep (a hotel
/// room's guests leave first).
pub(crate) fn closable(kind: Kind, state: UnitState) -> bool {
    kind.is_room()
        && !matches!(
            state,
            UnitState::Construction
                | UnitState::Fire
                | UnitState::Gutted
                | UnitState::Closed
                | UnitState::Asleep
        )
}

impl Simulation {
    /// Closes the room with this id. A hotel room's guests leave without
    /// paying and leave it clean. Returns whether it closed: false, changing
    /// nothing, for an unknown id, a floor or lobby tile, a room still being
    /// built, on fire or burned out, or one already closed. Not a step of
    /// the open undo gesture.
    pub fn close_room(&mut self, id: i64) -> bool {
        self.outside_the_gesture(|sim| sim.set_room_closed(id, true))
    }

    /// Reopens a room [`Simulation::close_room`] closed, to the state it
    /// had. Returns whether it reopened: false, changing nothing, for an
    /// unknown id or a room that is not closed.
    pub fn reopen_room(&mut self, id: i64) -> bool {
        self.outside_the_gesture(|sim| sim.set_room_closed(id, false))
    }

    /// Whether the room with this id is closed; false for an unknown id.
    pub fn is_room_closed(&self, id: i64) -> bool {
        self.tower
            .get_unit(id)
            .is_some_and(|u| u.state == UnitState::Closed)
    }

    fn set_room_closed(&mut self, id: i64, closed: bool) -> bool {
        let mode = self.tower.mode;
        let Some((u, at)) = self.tower.marked_by_id(id) else {
            return false;
        };
        if !u.kind.is_room() {
            return false;
        }
        if closed {
            if u.kind.is_hotel() && u.state == UnitState::Asleep {
                // The guests leave, and it closes empty.
                u.set_state(at, UnitState::Empty);
                u.set_occupants(at, 0);
            }
            if !closable(u.kind, u.state) {
                return false;
            }
            u.extras_mut().reopens_as = Some(u.state);
            u.set_state(at, UnitState::Closed);
        } else {
            if u.state != UnitState::Closed {
                return false;
            }
            let to = u.shown_state();
            u.set_state(at, to);
        }
        // A meal venue's or a shop's head count is its customers while it
        // is open, and nobody while it is closed.
        u.sync_visitor_occupants(at, mode);
        self.tower.bump_meal_overlay_revision();
        true
    }
}
