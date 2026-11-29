//! The decision routes of a design: who decides each decision class, and in which forum at
//! which cadence. The example pages and `orgspec simulate` read the same routes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use orgspec_sim::{HeldBy, Staffing};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;

use crate::node::duration_seconds;

/// A part of a design, as far as its route and its page read it.
#[derive(Deserialize)]
pub struct Part {
    pub block: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub every: Option<Value>,
    /// Who holds a position: `human`, `agent`, `mixed` or `service`, or `{ value, vary }`.
    #[serde(default)]
    pub held_by: Option<Value>,
    /// The seats of a position, or `{ value, vary }`.
    #[serde(default)]
    pub seats: Option<Value>,
    /// The role part a position plays.
    #[serde(default)]
    pub role: Option<Value>,
    /// The unit a position sits in.
    #[serde(default, rename = "in")]
    pub within: Option<Value>,
    /// The steps of a process.
    #[serde(default)]
    pub steps: Option<Value>,
}

/// A link of a design, as far as its route and its page read it.
#[derive(Deserialize)]
pub struct Link {
    pub from: String,
    pub carries: String,
    pub to: String,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    /// The time limit of an escalation.
    #[serde(default)]
    pub after: Option<Value>,
}

/// The parts and links of a design document.
#[derive(Deserialize)]
pub struct Decisions {
    pub parts: BTreeMap<String, Part>,
    #[serde(default)]
    pub links: Vec<Link>,
}

impl Decisions {
    pub fn load(path: &Path) -> Result<Decisions, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        serde_yaml_ng::from_str(&text).map_err(|error| error.to_string())
    }

    pub fn routes(&self) -> Vec<DecisionRoute<'_>> {
        routes(&self.parts, &self.links)
    }

    /// The routes as the example page of the design, named `name` in an error, reads them.
    pub fn page_routes(&self, name: &str) -> Result<Vec<PageRoute<'_>>, String> {
        page_routes(name, &self.parts, &self.links)
    }
}

/// A route as the example pages read it: the route, and `held_by` and `seats` of its decider
/// as `orgspec simulate` reads them ([`holder`]).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageRoute<'a> {
    #[serde(flatten)]
    pub route: DecisionRoute<'a>,
    pub held_by: &'static str,
    pub seats: u32,
}

/// The routes of a design, named `name` in an error, each with the holder of its decider.
pub fn page_routes<'a>(
    name: &str,
    parts: &'a BTreeMap<String, Part>,
    links: &'a [Link],
) -> Result<Vec<PageRoute<'a>>, String> {
    routes(parts, links)
        .into_iter()
        .map(|route| {
            let (held_by, staffing) =
                holder(name, "decider", route.decider, parts.get(route.decider))?;
            Ok(PageRoute {
                route,
                held_by: held_by.name(),
                seats: staffing.seats,
            })
        })
        .collect()
}

/// The most seats of a deciding position the model takes.
pub const MAX_SEATS: u32 = 100;

/// `held_by` and `seats` of `part`, the `who` named `label` in the design named `name`: one
/// seat held by a human when it has neither, as for a deciding unit.
pub fn holder(
    name: &str,
    who: &str,
    label: &str,
    part: Option<&Part>,
) -> Result<(HeldBy, Staffing), String> {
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
    let held_by = match part.and_then(|part| part.held_by.as_ref()) {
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
    let seats = match part.and_then(|part| part.seats.as_ref()) {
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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DecisionRoute<'a> {
    pub decision_class: &'a str,
    pub decider: &'a str,
    pub scope: Option<&'a str>,
    pub forum: Option<&'a str>,
    /// Zero for a direct decision; none when the forum has no cadence of whole time units.
    pub cadence_minutes: Option<f64>,
    pub cadence: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cadence_variants: Option<Vec<CadenceVariant<'a>>>,
    pub mode: Option<&'a str>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct CadenceVariant<'a> {
    pub label: &'a str,
    pub minutes: u64,
}

/// The longest meeting interval the model takes, in minutes: one year.
pub const MAX_FORUM_MINUTES: u32 = 525_600;

impl DecisionRoute<'_> {
    /// The meeting interval the model takes: zero for a direct decision, none when the forum
    /// has no whole number of minutes between one and [`MAX_FORUM_MINUTES`].
    pub fn forum_minutes(&self) -> Option<u32> {
        if self.forum.is_none() {
            return Some(0);
        }
        let minutes = self.cadence_minutes?;
        (minutes.fract() == 0.0 && (1.0..=f64::from(MAX_FORUM_MINUTES)).contains(&minutes))
            .then_some(minutes as u32)
    }
}

/// The route a design's page opens with: the first direct one, else the supported forum
/// route with the shortest interval, else the first.
pub fn first_route(routes: &[&DecisionRoute<'_>]) -> Option<usize> {
    if routes.is_empty() {
        return None;
    }
    if let Some(direct) = routes.iter().position(|route| route.forum.is_none()) {
        return Some(direct);
    }
    let mut best = 0;
    let mut shortest = u32::MAX;
    for (index, route) in routes.iter().enumerate() {
        if let Some(minutes) = route.forum_minutes()
            && minutes < shortest
        {
            best = index;
            shortest = minutes;
        }
    }
    Some(best)
}

struct Forum<'a> {
    name: &'a str,
    scope: Option<&'a str>,
    every: Option<&'a Value>,
}

pub fn routes<'a>(parts: &'a BTreeMap<String, Part>, links: &'a [Link]) -> Vec<DecisionRoute<'a>> {
    let mut forums: BTreeMap<&str, Vec<Forum<'_>>> = BTreeMap::new();
    for link in links.iter().filter(|link| link.carries == "settles") {
        if let Some(part) = parts.get(&link.from)
            && part.block == "forum"
        {
            forums.entry(&link.to).or_default().push(Forum {
                name: &link.from,
                scope: link.scope.as_deref(),
                every: part.every.as_ref(),
            });
        }
    }

    let mut routes = Vec::new();
    for link in links.iter().filter(|link| link.carries == "decides") {
        if !parts.contains_key(&link.from)
            || !parts
                .get(&link.to)
                .is_some_and(|part| part.block == "decision_class")
        {
            continue;
        }
        let scope = link.scope.as_deref();
        let start = routes.len();
        for forum in forums.get(link.to.as_str()).into_iter().flatten() {
            if forum.scope.is_none() || forum.scope == scope {
                routes.push(decision_route(link, Some(forum)));
            }
        }
        if routes.len() == start {
            routes.push(decision_route(link, None));
        }
    }
    routes
}

fn decision_route<'a>(link: &'a Link, forum: Option<&Forum<'a>>) -> DecisionRoute<'a> {
    let every = forum.and_then(|forum| forum.every);
    let cadence = every.and_then(cadence_value);
    DecisionRoute {
        decision_class: &link.to,
        decider: &link.from,
        scope: link.scope.as_deref(),
        forum: forum.map(|forum| forum.name),
        cadence_minutes: match forum {
            None => Some(0.0),
            Some(_) => cadence
                .and_then(duration_seconds)
                .filter(|seconds| *seconds > 0)
                .map(|seconds| seconds as f64 / 60.0),
        },
        cadence,
        cadence_variants: every.and_then(cadence_variants),
        mode: link.mode.as_deref(),
    }
}

pub fn cadence_value(value: &Value) -> Option<&str> {
    value.get("value").unwrap_or(value).as_str()
}

pub fn cadence_variants(every: &Value) -> Option<Vec<CadenceVariant<'_>>> {
    let values = every.get("vary")?.as_sequence()?;
    let mut seen = BTreeSet::new();
    let mut variants = Vec::new();
    for label in values.iter().filter_map(Value::as_str) {
        let Some(seconds) = duration_seconds(label) else {
            continue;
        };
        let minutes = seconds / 60;
        if seconds.is_multiple_of(60)
            && (1..=u64::from(MAX_FORUM_MINUTES)).contains(&minutes)
            && seen.insert(minutes)
        {
            variants.push(CadenceVariant { label, minutes });
        }
    }
    Some(variants)
}
