//! `orgspec simulate`: the decision-queue model of `orgspec-sim` on several designs under one
//! load, read side by side.
//!
//! Each design gives one decision route, chosen as its example page chooses it, and the model
//! takes the route's meeting interval from the design, and from the deciding part its `seats`
//! and its `held_by` with the default profile of that holder kind ([`orgspec_sim::Profile`]).
//! Everything else is the load, the same for every design.
//!
//! Beside the route, the work model of [`orgspec_sim::work`] runs work items through the
//! processes of each design: each step at the positions that play its role, with their `seats`,
//! `held_by`, unit and escalation.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use orgspec_sim::work::{
    self, Activity, Escalation, Flow, Organization, Scoped, WorkLoad, WorkReading,
};
use orgspec_sim::{HeldBy, Inputs, Profile, Staffing, measure_staffed};
use serde::Serialize;
use serde_yaml_ng::Value;

use crate::node::duration_seconds;
use crate::routes::{DecisionRoute, Decisions, Part, cadence_value, first_route};

/// The load every design is run under. A field left out takes the default of the example
/// pages; `days` then covers the longest meeting interval of the chosen routes plus a week.
/// `items_per_day` and `step_minutes` are the work load; zero items runs no work.
#[derive(Clone, Copy, Debug, Default)]
pub struct Load {
    pub requests_per_day: Option<u32>,
    pub handling_minutes: Option<u32>,
    pub days: Option<u32>,
    pub seed: Option<u32>,
    pub items_per_day: Option<u32>,
    pub step_minutes: Option<u32>,
}

pub const REQUESTS_PER_DAY: u32 = 12;
pub const HANDLING_MINUTES: u32 = 90;
pub const SEED: u32 = 42;
/// Work items that arrive each day at each process.
pub const ITEMS_PER_DAY: u32 = 24;
/// Minutes a human takes for one step of a process.
pub const STEP_MINUTES: u32 = 30;

#[derive(Serialize)]
pub struct Comparison<'a> {
    pub load: Applied,
    pub designs: Vec<Reading<'a>>,
    /// The work load; none when no work items arrive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work_load: Option<WorkLoad>,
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
    /// The work model run on the processes of the design; none when no work items arrive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work: Option<WorkReading>,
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
    let decider = design.decisions.parts.get(route.decider);
    holder(design, "decider", route.decider, decider)
}

/// `held_by` and `seats` of `part`, the `who` named `label`: one seat held by a human when it
/// has neither.
fn holder(
    design: &Design,
    who: &str,
    label: &str,
    decider: Option<&Part>,
) -> Result<(HeldBy, Staffing), String> {
    let name = design.file.display();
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
                    "{name}: the {who} {label} is held by {}; the model has profiles for {}",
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
                        "{name}: the {who} {label} has {} seats; the model takes 1 to {MAX_SEATS}",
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

fn text(value: Option<&Value>) -> Option<&str> {
    value.and_then(Value::as_str)
}

/// The positions and processes of `design` as the work model reads them.
///
/// A process is owned by the unit its accountable position sits in. Its steps name a role and
/// an activity (`do` when it names none or one the model does not know). The positions read are
/// those that play the role of a step, and the positions their escalations reach, in the order
/// of their names. A position escalates along its first `escalates` link with an `after` the
/// model takes (a duration of at least one minute, rounded up to whole minutes, at most a year);
/// a link that ends at a part that is no position counts the escalation and keeps the item.
pub fn organization(design: &Design) -> Result<Organization, String> {
    let parts = &design.decisions.parts;
    let links = &design.decisions.links;
    let of_block =
        |name: &str, block: &str| parts.get(name).is_some_and(|part| part.block == block);
    let unit_of = |name: &str| text(parts.get(name).and_then(|part| part.within.as_ref()));
    let mut processes = Vec::new();
    let mut roles = BTreeSet::new();
    for (name, part) in parts.iter().filter(|(_, part)| part.block == "process") {
        let steps: Vec<work::Step> = part
            .steps
            .as_ref()
            .and_then(Value::as_sequence)
            .into_iter()
            .flatten()
            .map(|step| work::Step {
                role: text(step.get("role")).unwrap_or_default().to_string(),
                activity: text(step.get("activity"))
                    .and_then(Activity::parse)
                    .unwrap_or(Activity::Do),
            })
            .collect();
        roles.extend(steps.iter().map(|step| step.role.clone()));
        let unit = links
            .iter()
            .find(|link| {
                link.carries == "accountable"
                    && link.to == *name
                    && of_block(&link.from, "position")
            })
            .and_then(|link| unit_of(&link.from))
            .map(str::to_string);
        processes.push(work::Process {
            name: name.clone(),
            unit,
            steps,
        });
    }

    let escalation_of = |name: &str| {
        links.iter().find_map(|link| {
            if link.carries != "escalates" || link.from != name {
                return None;
            }
            let seconds = link
                .after
                .as_ref()
                .and_then(cadence_value)
                .and_then(duration_seconds)?;
            let minutes = u32::try_from(seconds.div_ceil(60))
                .unwrap_or(u32::MAX)
                .min(crate::routes::MAX_FORUM_MINUTES);
            (minutes > 0).then_some((link.to.as_str(), minutes))
        })
    };
    let mut used: BTreeSet<&str> = parts
        .iter()
        .filter(|(_, part)| {
            part.block == "position"
                && text(part.role.as_ref()).is_some_and(|role| roles.contains(role))
        })
        .map(|(name, _)| name.as_str())
        .collect();
    let mut open: Vec<&str> = used.iter().copied().collect();
    while let Some(name) = open.pop() {
        if let Some((to, _)) = escalation_of(name)
            && of_block(to, "position")
            && used.insert(to)
        {
            open.push(to);
        }
    }
    let index: BTreeMap<&str, usize> = used
        .iter()
        .enumerate()
        .map(|(i, name)| (*name, i))
        .collect();
    let mut positions = Vec::with_capacity(used.len());
    for name in &used {
        let part = parts.get(*name);
        let (_, staffing) = holder(design, "position", name, part)?;
        positions.push(work::Position {
            name: (*name).to_string(),
            role: text(part.and_then(|part| part.role.as_ref()))
                .unwrap_or_default()
                .to_string(),
            unit: unit_of(name).map(str::to_string),
            seats: staffing.seats,
            profile: staffing.profile,
            escalation: escalation_of(name).map(|(to, after_minutes)| Escalation {
                to: index.get(to).copied(),
                after_minutes,
            }),
        });
    }
    Ok(Organization {
        positions,
        processes,
    })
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
    let work_load = WorkLoad {
        items_per_day: load.items_per_day.unwrap_or(ITEMS_PER_DAY),
        step_minutes: load.step_minutes.unwrap_or(STEP_MINUTES),
        days: applied.days,
        seed: applied.seed,
    };
    let work_load = (work_load.items_per_day > 0).then_some(work_load);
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
            work: None,
        });
    }
    if let Some(work_load) = work_load {
        for (design, reading) in designs.iter().zip(&mut readings) {
            let organization = organization(design)?;
            reading.work =
                Some(work::run(&organization, work_load).map_err(|error| error.to_string())?);
        }
    }
    Ok(Comparison {
        load: applied,
        designs: readings,
        work_load,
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
    /// and KPI. With a work load, an empty line, one line for it and the work table: one row
    /// per KPI of the organization, then of each unit and each role.
    pub fn lines(&self) -> Vec<String> {
        let load = self.load;
        let mut lines = vec![format!(
            "orgspec simulate: {} requests/day, {} min handling, {} days, seed {}",
            load.requests_per_day, load.handling_minutes, load.days, load.seed
        )];
        table(&self.decision_rows(), self.designs.len(), &mut lines);
        if let Some(work) = self.work_load {
            lines.push(String::new());
            lines.push(format!(
                "work: {} items/day per process, {} min a step, {} days, seed {}",
                work.items_per_day, work.step_minutes, work.days, work.seed
            ));
            table(&self.work_rows(), self.designs.len(), &mut lines);
        }
        lines
    }

    /// The rows of the decision table: the files of the designs, then one row per route field
    /// and KPI, one cell per design.
    pub fn decision_rows(&self) -> Vec<(String, Vec<String>)> {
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
        rows.into_iter()
            .map(|(name, cells)| (name.to_string(), cells))
            .collect()
    }

    /// The rows of the work table: the files of the designs, then the organization, each unit
    /// and each role, one cell per design.
    pub fn work_rows(&self) -> Vec<(String, Vec<String>)> {
        let works: Vec<Option<&WorkReading>> =
            self.designs.iter().map(|d| d.work.as_ref()).collect();
        let row = |f: &dyn Fn(&WorkReading) -> String| -> Vec<String> {
            works
                .iter()
                .map(|work| work.map_or_else(|| "-".to_string(), f))
                .collect()
        };
        let mut rows = vec![(
            "design".to_string(),
            self.designs.iter().map(|d| d.file.clone()).collect(),
        )];
        rows.push(("processes".into(), row(&|w| w.processes.to_string())));
        rows.push(("items_arrived".into(), row(&|w| w.flow.arrived.to_string())));
        rows.push((
            "items_completed".into(),
            row(&|w| w.flow.completed.to_string()),
        ));
        let flow_rows = |prefix: &str, flow: &dyn Fn(&WorkReading) -> Option<&Flow>| {
            let cell = |f: &dyn Fn(&Flow) -> String| -> Vec<String> {
                row(&|w| flow(w).map_or_else(|| "-".to_string(), f))
            };
            vec![
                (
                    format!("{prefix}throughput_per_day"),
                    cell(&|f| format!("{:.1}", f.throughput_per_day)),
                ),
                (format!("{prefix}backlog"), cell(&|f| f.backlog.to_string())),
                (
                    format!("{prefix}lead_time_median_minutes"),
                    cell(&|f| shown(f.lead_time_median_minutes, |m| format!("{m:.1}"))),
                ),
                (
                    format!("{prefix}lead_time_p90_minutes"),
                    cell(&|f| shown(f.lead_time_p90_minutes, |m| m.to_string())),
                ),
                (
                    format!("{prefix}escalation_rate"),
                    cell(&|f| shown(f.escalation_rate, |r| format!("{r:.3}"))),
                ),
            ]
        };
        rows.extend(flow_rows("", &|w| Some(&w.flow)));
        rows.push(("steps_reworked".into(), row(&|w| w.reworked.to_string())));
        rows.push(("handoffs".into(), row(&|w| w.handoffs.to_string())));
        rows.push(("escalations".into(), row(&|w| w.escalations.to_string())));
        let names = |scopes: &dyn Fn(&WorkReading) -> &[Scoped]| -> BTreeSet<String> {
            works
                .iter()
                .flatten()
                .flat_map(|work| scopes(work).iter().map(|scope| scope.name.clone()))
                .collect()
        };
        for unit in names(&|w| &w.units) {
            rows.extend(flow_rows(&format!("unit:{unit}."), &|w| {
                w.units.iter().find(|s| s.name == unit).map(|s| &s.flow)
            }));
        }
        for role in names(&|w| &w.roles) {
            rows.extend(flow_rows(&format!("role:{role}."), &|w| {
                w.roles.iter().find(|s| s.name == role).map(|s| &s.flow)
            }));
        }
        rows
    }
}

fn shown<T>(value: Option<T>, f: impl Fn(T) -> String) -> String {
    value.map_or_else(|| "-".to_string(), f)
}

/// Appends `rows` to `lines` as a table: the row name, then one column per design.
fn table(rows: &[(String, Vec<String>)], columns: usize, lines: &mut Vec<String>) {
    let first = rows.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|column| {
            rows.iter()
                .map(|(_, cells)| cells[column].len())
                .max()
                .unwrap_or(0)
        })
        .collect();
    for (name, cells) in rows {
        let mut line = format!("{name:<first$}");
        for (cell, width) in cells.iter().zip(&widths) {
            line.push_str(&format!("  {cell:<width$}"));
        }
        lines.push(line.trim_end().to_string());
    }
}
