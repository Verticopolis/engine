//! The elevator readouts: the stats screen's utilization list
//! (`elevatorStats`, the retired TypeScript `src/engine/sim/congestion.ts`) and the transport
//! inspector and editor's detail (`transportCapacity`, `elevatorUtilization`,
//! `elevatorHourlyLoad`, `elevatorOriginLoad`, `lobbyFloors`, `stopsAt`).
//! Hourly load, origins and utilization are the engine's transient telemetry
//! (`telemetry.rs`), so a freshly loaded tower reads them empty, as on the
//! TypeScript side.

use indexmap::IndexMap;
use serde_json::{json, Value};

use crate::facilities::Kind;
use crate::sim::Simulation;
use crate::tower::Transport;

/// Policy names shared by the JSON and numeric shaft cards.
pub(crate) const STOP_POLICIES: [&str; 3] = ["all", "classicExpress", "modernExpress"];

/// A passenger shaft whose average car load is above this share reads as near
/// capacity on its card. The cutoff is the engine's; the card only words it.
pub const NEAR_CAPACITY_UTILIZATION: f64 = 0.85;

/// Whether an average car load is near capacity. A shaft with no reading
/// (NaN) is not.
pub fn is_near_capacity(utilization: f64) -> bool {
    utilization > NEAR_CAPACITY_UTILIZATION
}

/// One passenger shaft's row on the stats screen (`ElevatorStatsRow`).
#[derive(Debug, Clone, PartialEq)]
pub struct ElevatorRow {
    pub id: i64,
    pub kind: Kind,
    pub bottom: i64,
    pub top: i64,
    pub cars: i64,
    pub capacity: f64,
    pub utilization: f64,
}

fn ring_json(slots: &[IndexMap<i64, f64>]) -> Value {
    Value::Array(
        slots
            .iter()
            .map(|s| Value::Array(s.iter().map(|(f, n)| json!([f, n])).collect()))
            .collect(),
    )
}

#[doc(hidden)]
impl Simulation {
    pub(crate) fn shaft_stop_summary(
        &self,
        t: &Transport,
        served: &[i64],
    ) -> Option<(&'static str, usize)> {
        if !t.kind.is_elevator() {
            return None;
        }
        let express = t.kind == Kind::ElevatorExpress;
        let classic = self.tower.mode.express_stops_on_15th_floors();
        let policy = if !express {
            STOP_POLICIES[0]
        } else if classic {
            STOP_POLICIES[1]
        } else {
            STOP_POLICIES[2]
        };
        let skipped = (t.bottom..=t.top)
            .filter(|&floor| {
                let eligible = !express
                    || self.tower.express_may_stop(floor)
                    || (!classic && (floor == t.bottom || floor == t.top));
                eligible && served.binary_search(&floor).is_err()
            })
            .count();
        Some((policy, skipped))
    }

    /// `elevatorStats()` as typed rows: each passenger elevator's served
    /// range, cars, capacity per trip and average fullness, busiest first (a
    /// stable sort, so equal readings keep build order).
    pub fn elevator_rows(&self) -> Vec<ElevatorRow> {
        let mut rows: Vec<ElevatorRow> = Vec::new();
        for t in &self.tower.transports {
            if !t.kind.is_elevator() || t.kind.is_staff_only_transport() {
                continue;
            }
            // A reading that is not a number sorts as idle, so the order is total.
            let reading = self.telemetry.util.get(&t.id).copied().unwrap_or(0.0);
            rows.push(ElevatorRow {
                id: t.id,
                kind: t.kind,
                bottom: t.bottom,
                top: t.top,
                cars: t.cars,
                capacity: Simulation::transport_capacity(t.kind, t.cars),
                utilization: if reading.is_nan() { 0.0 } else { reading },
            });
        }
        rows.sort_by(|a, b| b.utilization.total_cmp(&a.utilization));
        rows
    }

    /// `elevatorStats()`: [`Simulation::elevator_rows`] as JSON.
    pub fn elevator_stats(&self) -> Value {
        Value::Array(
            self.elevator_rows()
                .into_iter()
                .map(|r| {
                    json!({
                        "id": r.id,
                        "kind": r.kind.as_str(),
                        "bottom": r.bottom,
                        "top": r.top,
                        "cars": r.cars,
                        "capacity": r.capacity,
                        "utilization": r.utilization,
                    })
                })
                .collect(),
        )
    }

    /// What the transport inspector and editor read for shaft `id`, or `None`
    /// for an id that is not a shaft. `stops` lists an elevator's floors top
    /// to bottom with whether it stops there, whether the floor carries a
    /// lobby, and whether it is an end of the shaft.
    pub fn transport_detail(&self, id: i64) -> Option<Value> {
        let t = self.tower.get_transport(id)?;
        let served_floors = if t.kind.is_elevator() {
            self.tower.stops_of(t)
        } else {
            Vec::new()
        };
        let summary = self.shaft_stop_summary(t, &served_floors);
        let tel = &self.telemetry;
        let utilization = if t.kind.is_elevator() {
            tel.util.get(&id).copied()
        } else {
            None
        };
        let hourly = tel
            .hourly
            .get(&id)
            .map(|r| json!({ "weekday": r.weekday, "weekend": r.weekend }));
        let origins = tel
            .origins
            .get(&id)
            .map(|r| json!({ "weekday": ring_json(&r.weekday), "weekend": ring_json(&r.weekend) }));
        let stops: Vec<Value> = if t.kind.is_elevator() {
            let lobbies = self.tower.lobby_floors();
            (t.bottom..=t.top)
                .rev()
                .map(|fl| {
                    let is_served = served_floors.binary_search(&fl).is_ok();
                    json!({
                        "floor": fl,
                        "served": is_served,
                        "lobby": lobbies.binary_search(&fl).is_ok(),
                        "endpoint": fl == t.bottom || fl == t.top,
                        "toggles": self.tower.stop_toggles(t, fl, is_served),
                    })
                })
                .collect()
        } else {
            Vec::new()
        };
        Some(json!({
            "id": t.id,
            "kind": t.kind.as_str(),
            "x": t.x,
            "width": t.width,
            "bottom": t.bottom,
            "top": t.top,
            "cars": t.cars,
            "capacity": Simulation::transport_capacity(t.kind, t.cars),
            "utilization": utilization,
            "nearCapacity": utilization.is_some_and(is_near_capacity),
            "hourly": hourly,
            "origins": origins,
            "stops": stops,
            "stopPolicy": summary.map(|s| s.0),
            "skippedStops": summary.map(|s| s.1),
        }))
    }
}
