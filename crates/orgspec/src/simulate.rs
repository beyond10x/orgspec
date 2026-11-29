//! `orgspec simulate`: the decision-queue model of `orgspec-sim` on several designs under one
//! load, read side by side.
//!
//! Each design gives one decision route, chosen as its example page chooses it, and the model
//! takes the route's meeting interval from the design, and from the deciding part its `seats`
//! and its `held_by` with the default profile of that holder kind ([`orgspec_sim::Profile`]).
//! Everything else is the load, the same for every design.

use std::path::{Path, PathBuf};

use orgspec_sim::{HeldBy, Inputs, Profile, Staffing, measure_staffed};
use serde::Serialize;
use serde_yaml_ng::Value;

use crate::routes::{DecisionRoute, Decisions, first_route};

/// The load every design is run under. A field left out takes the default of the example
/// pages; `days` then covers the longest meeting interval of the chosen routes plus a week.
#[derive(Clone, Copy, Debug, Default)]
pub struct Load {
    pub requests_per_day: Option<u32>,
    pub handling_minutes: Option<u32>,
    pub days: Option<u32>,
    pub seed: Option<u32>,
}

pub const REQUESTS_PER_DAY: u32 = 12;
pub const HANDLING_MINUTES: u32 = 90;
pub const SEED: u32 = 42;

#[derive(Serialize)]
pub struct Comparison<'a> {
    pub load: Applied,
    pub designs: Vec<Reading<'a>>,
}

#[derive(Clone, Copy, Serialize)]
pub struct Applied {
    pub requests_per_day: u32,
    pub handling_minutes: u32,
    pub days: u32,
    pub seed: u32,
}

#[derive(Serialize)]
pub struct Reading<'a> {
    pub file: String,
    pub route: &'a DecisionRoute<'a>,
    pub forum_minutes: u32,
    /// `held_by` of the deciding part; `human` when it has none.
    pub held_by: &'static str,
    /// `seats` of the deciding part; one when it has none.
    pub seats: u32,
    pub profile: Profile,
    pub arrived: u32,
    pub completed: u32,
    pub pending: u32,
    pub reworked: u32,
    pub mean_wait_minutes: Option<f64>,
    pub decision_latency_seconds: Option<u32>,
}

/// A design as read from its file.
pub struct Design {
    pub file: PathBuf,
    decisions: Decisions,
}

impl Design {
    pub fn load(file: &Path) -> Result<Design, String> {
        let decisions =
            Decisions::load(file).map_err(|error| format!("{}: {error}", file.display()))?;
        Ok(Design {
            file: file.to_path_buf(),
            decisions,
        })
    }
}

/// The route of `design` the model runs: of the routes of the first class in `classes` the
/// design has one for, or of all its routes when `classes` is empty, the one its page opens
/// with.
fn chosen<'a>(
    design: &'a Design,
    routes: &'a [DecisionRoute<'a>],
    classes: &[String],
) -> Result<(&'a DecisionRoute<'a>, u32), String> {
    let name = design.file.display();
    if routes.is_empty() {
        return Err(format!(
            "{name}: the design has no decision route (no part decides a decision_class)"
        ));
    }
    let candidates: Vec<&DecisionRoute<'_>> = if classes.is_empty() {
        routes.iter().collect()
    } else {
        let class = classes
            .iter()
            .find(|class| routes.iter().any(|route| route.decision_class == *class))
            .ok_or_else(|| {
                let mut have: Vec<&str> = routes.iter().map(|route| route.decision_class).collect();
                have.sort_unstable();
                have.dedup();
                format!(
                    "{name}: no decision route for {}; its classes: {}",
                    classes.join(", "),
                    have.join(", ")
                )
            })?;
        routes
            .iter()
            .filter(|route| route.decision_class == class)
            .collect()
    };
    let route = candidates[first_route(&candidates).unwrap_or(0)];
    let minutes = route.forum_minutes().ok_or_else(|| {
        format!(
            "{name}: the forum {} of {} has no meeting interval the model takes (whole minutes, 1 to {})",
            route.forum.unwrap_or_default(),
            route.decision_class,
            crate::routes::MAX_FORUM_MINUTES
        )
    })?;
    Ok((route, minutes))
}

/// The most seats of a deciding position the model takes.
pub const MAX_SEATS: u32 = 100;

/// Who decides on `route` and on how many seats: `held_by` and `seats` of the deciding part.
/// A part without them, such as a unit, is one seat held by a human.
fn staffing(design: &Design, route: &DecisionRoute<'_>) -> Result<(HeldBy, Staffing), String> {
    let name = design.file.display();
    let decider = design.decisions.parts.get(route.decider);
    let shown = |value: &Value| {
        value.as_str().map_or_else(
            || {
                serde_yaml_ng::to_string(value)
                    .unwrap_or_default()
                    .trim()
                    .to_string()
            },
            str::to_string,
        )
    };
    let held_by = match decider.and_then(|part| part.held_by.as_ref()) {
        None => HeldBy::Human,
        Some(value) => {
            let value = value.get("value").unwrap_or(value);
            value.as_str().and_then(HeldBy::parse).ok_or_else(|| {
                let kinds: Vec<&str> = HeldBy::ALL.iter().map(|kind| kind.name()).collect();
                format!(
                    "{name}: the decider {} is held by {}; the model has profiles for {}",
                    route.decider,
                    shown(value),
                    kinds.join(", ")
                )
            })?
        }
    };
    let seats = match decider.and_then(|part| part.seats.as_ref()) {
        None => 1,
        Some(value) => {
            let value = value.get("value").unwrap_or(value);
            value
                .as_u64()
                .and_then(|seats| u32::try_from(seats).ok())
                .filter(|seats| (1..=MAX_SEATS).contains(seats))
                .ok_or_else(|| {
                    format!(
                        "{name}: the decider {} has {} seats; the model takes 1 to {MAX_SEATS}",
                        route.decider,
                        shown(value)
                    )
                })?
        }
    };
    Ok((
        held_by,
        Staffing {
            seats,
            profile: held_by.profile(),
        },
    ))
}

/// The days the example page proposes for a meeting interval: the interval plus a week,
/// between 14 and 90 days.
pub fn page_days(forum_minutes: u32) -> u32 {
    (forum_minutes.div_ceil(24 * 60) + 7).clamp(14, 90)
}

/// Runs the model on every design under one load.
pub fn compare<'a>(
    designs: &'a [Design],
    routes: &'a [Vec<DecisionRoute<'a>>],
    classes: &[String],
    load: Load,
) -> Result<Comparison<'a>, String> {
    let mut chosen_routes = Vec::with_capacity(designs.len());
    for (design, routes) in designs.iter().zip(routes) {
        let (route, minutes) = chosen(design, routes, classes)?;
        chosen_routes.push((route, minutes, staffing(design, route)?));
    }
    let applied = Applied {
        requests_per_day: load.requests_per_day.unwrap_or(REQUESTS_PER_DAY),
        handling_minutes: load.handling_minutes.unwrap_or(HANDLING_MINUTES),
        days: load.days.unwrap_or_else(|| {
            chosen_routes
                .iter()
                .map(|(_, minutes, _)| page_days(*minutes))
                .max()
                .unwrap_or(14)
        }),
        seed: load.seed.unwrap_or(SEED),
    };
    let mut readings = Vec::with_capacity(designs.len());
    for (design, (route, forum_minutes, (held_by, staffing))) in designs.iter().zip(chosen_routes) {
        let measured = measure_staffed(
            Inputs {
                requests_per_day: applied.requests_per_day,
                handling_minutes: applied.handling_minutes,
                days: applied.days,
                seed: applied.seed,
                forum_minutes,
            },
            staffing,
        )
        .map_err(|error| error.to_string())?;
        let last = measured.daily.last();
        readings.push(Reading {
            file: design.file.display().to_string(),
            route,
            forum_minutes,
            held_by: held_by.name(),
            seats: staffing.seats,
            profile: staffing.profile,
            arrived: last.map_or(0, |day| day.total_arrived),
            completed: measured.completed,
            pending: measured.pending,
            reworked: measured.reworked,
            mean_wait_minutes: last.and_then(|day| day.run_mean_wait_minutes),
            decision_latency_seconds: measured.decision_latency_seconds,
        });
    }
    Ok(Comparison {
        load: applied,
        designs: readings,
    })
}

/// The routes of every design, in the order of `designs`.
pub fn routes_of(designs: &[Design]) -> Vec<Vec<DecisionRoute<'_>>> {
    designs
        .iter()
        .map(|design| design.decisions.routes())
        .collect()
}

impl Comparison<'_> {
    /// One line for the load, then a table: one column per design, one row per route field
    /// and KPI.
    pub fn lines(&self) -> Vec<String> {
        let load = self.load;
        let mut lines = vec![format!(
            "orgspec simulate: {} requests/day, {} min handling, {} days, seed {}",
            load.requests_per_day, load.handling_minutes, load.days, load.seed
        )];
        let mut rows: Vec<(&str, Vec<String>)> = vec![(
            "design",
            self.designs.iter().map(|d| d.file.clone()).collect(),
        )];
        let row = |f: &dyn Fn(&Reading<'_>) -> String| -> Vec<String> {
            self.designs.iter().map(f).collect()
        };
        rows.push(("decision_class", row(&|d| d.route.decision_class.into())));
        rows.push(("scope", row(&|d| d.route.scope.unwrap_or("-").into())));
        rows.push(("decider", row(&|d| d.route.decider.into())));
        rows.push(("held_by", row(&|d| d.held_by.into())));
        rows.push(("seats", row(&|d| d.seats.to_string())));
        rows.push(("forum", row(&|d| d.route.forum.unwrap_or("direct").into())));
        rows.push(("forum_minutes", row(&|d| d.forum_minutes.to_string())));
        rows.push(("arrived", row(&|d| d.arrived.to_string())));
        rows.push(("completed", row(&|d| d.completed.to_string())));
        rows.push(("pending", row(&|d| d.pending.to_string())));
        rows.push(("reworked", row(&|d| d.reworked.to_string())));
        rows.push((
            "mean_wait_minutes",
            row(&|d| {
                d.mean_wait_minutes
                    .map_or_else(|| "-".into(), |m| format!("{m:.1}"))
            }),
        ));
        rows.push((
            "decision_latency_seconds",
            row(&|d| {
                d.decision_latency_seconds
                    .map_or_else(|| "-".into(), |s| s.to_string())
            }),
        ));
        let first = rows.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
        let widths: Vec<usize> = (0..self.designs.len())
            .map(|column| {
                rows.iter()
                    .map(|(_, cells)| cells[column].len())
                    .max()
                    .unwrap_or(0)
            })
            .collect();
        for (name, cells) in &rows {
            let mut line = format!("{name:<first$}");
            for (cell, width) in cells.iter().zip(&widths) {
                line.push_str(&format!("  {cell:<width$}"));
            }
            lines.push(line.trim_end().to_string());
        }
        lines
    }
}
