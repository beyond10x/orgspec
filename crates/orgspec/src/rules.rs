//! Selectors, the defaults and the rule forms of the types, applied to a design.

use crate::blocks;
use crate::check::Violation;
use crate::design::{Link, Model, Part};
use crate::graph;
use crate::node::Node;
use crate::types::{Direction, Form, Same, Scope, Selector};
use std::collections::{BTreeMap, BTreeSet};

/// Whether the part is of a kind in `wanted`, or of a kind that refines one.
fn of_kind(m: &Model, part: &Part, wanted: &[Node]) -> bool {
    m.kinds(part)
        .iter()
        .any(|kind| wanted.iter().any(|w| w.text() == kind.name))
}

/// Whether `role` names a role part of a kind in `wanted`.
fn role_of_kind(m: &Model, role: Option<String>, wanted: &[Node]) -> bool {
    role.and_then(|role| m.part(&role))
        .is_some_and(|role| role.block() == Some("role") && of_kind(m, role, wanted))
}

/// Whether the selector picks the part: every term matches.
pub fn matches(m: &Model, selector: &Selector, part: &Part) -> bool {
    selector
        .terms
        .iter()
        .all(|(key, wanted)| match key.as_str() {
            "kind" => of_kind(m, part, wanted),
            "role_kind" => role_of_kind(m, m.text(part, "role"), wanted),
            "in_kind" => m
                .text(part, "in")
                .and_then(|unit| m.part(&unit))
                .is_some_and(|unit| unit.block() == Some("unit") && of_kind(m, unit, wanted)),
            "border" => {
                let listed = m.design.border.contains(&part.name);
                wanted.iter().any(|w| w.as_bool() == Some(listed))
            }
            field => m.value(part, field).is_some_and(|value| match &value {
                Node::Seq(items) => items.iter().any(|i| wanted.iter().any(|w| w.same(i))),
                one => wanted.iter().any(|w| w.same(one)),
            }),
        })
}

/// Whether a matcher of steps picks the step of a process: every term matches. `role` is the
/// name of the step's role part, `role_kind` the kind of that part.
fn step_matches(m: &Model, matcher: &Selector, step: &Node) -> bool {
    let named = |key: &str| step.get(key).and_then(Node::scalar_text);
    matcher
        .terms
        .iter()
        .all(|(key, wanted)| match key.as_str() {
            "role_kind" => role_of_kind(m, named("role"), wanted),
            key => named(key).is_some_and(|value| wanted.iter().any(|w| w.text() == value)),
        })
}

/// Whether `other` lies where `same` wants it, seen from `part`.
fn placed(m: &Model, same: Option<Same>, part: &Part, other: &Part) -> bool {
    let units = || m.unit_of(part).zip(m.unit_of(other));
    match same {
        None => true,
        Some(Same::Unit) => units().is_some_and(|(a, b)| a == b),
        Some(Same::Parent) => units().is_some_and(|(a, b)| same_parent(m, &a, &b)),
    }
}

/// Two units are equal or are `in` the same part.
fn same_parent(m: &Model, a: &str, b: &str) -> bool {
    a == b
        || m.parent_of(a)
            .zip(m.parent_of(b))
            .is_some_and(|(x, y)| x == y)
}

/// Applies every default once, in the order of their ids, and returns the links each added.
/// A default with `direction: in` looks for a link that ends at the part and adds one from the
/// other end; one with `direction: out` looks for one that starts there and adds one to it.
pub fn apply_defaults(m: &mut Model) -> BTreeMap<String, Vec<String>> {
    let (design, set) = (m.design, m.set);
    let mut added = BTreeMap::new();
    for default in set.defaults() {
        let mut links = Vec::new();
        for part in &design.parts {
            let carries_already = m.links.iter().any(|link| {
                let end = match default.direction {
                    Direction::In => &link.to,
                    Direction::Out => &link.from,
                };
                end.as_deref() == Some(part.name.as_str())
                    && link.carries.as_deref() == Some(default.carries.as_str())
            });
            if carries_already || !matches(m, &default.each, part) {
                continue;
            }
            let others: Vec<&Part> = design
                .parts
                .iter()
                .filter(|other| {
                    other.name != part.name
                        && matches(m, &default.other, other)
                        && placed(m, default.other.same, part, other)
                })
                .collect();
            if let [other] = others.as_slice() {
                let (from, to) = match default.direction {
                    Direction::In => (&other.name, &part.name),
                    Direction::Out => (&part.name, &other.name),
                };
                links.push(Link::added(from, to, &default.carries, &default.id));
            }
        }
        added.insert(default.id.clone(), links.iter().map(Link::name).collect());
        m.links.extend(links);
    }
    added
}

/// The ends of the chains that start at `start`: the names reached over one edge or more that
/// have no edge of their own, sorted. Fails with the names on a cycle a chain reaches, sorted:
/// such a chain has no end.
pub fn chain_ends(graph: &graph::Graph, start: &str) -> Result<Vec<String>, Vec<String>> {
    let reached = graph::reach(graph, start);
    let looping: Vec<String> = reached
        .iter()
        .filter(|name| graph::reach(graph, name).contains(*name))
        .cloned()
        .collect();
    if !looping.is_empty() {
        return Err(looping);
    }
    Ok(reached
        .into_iter()
        .filter(|name| graph.get(name).is_none_or(Vec::is_empty))
        .collect())
}

fn count_fault(n: u64, min: Option<u64>, max: Option<u64>) -> Option<String> {
    match (min, max) {
        (Some(min), _) if n < min => Some(format!("fewer than min {min}")),
        (_, Some(max)) if n > max => Some(format!("more than max {max}")),
        _ => None,
    }
}

/// Applies every rule of the design's types and returns the violations.
pub fn check(m: &Model) -> Vec<Violation> {
    let mut out = Vec::new();
    let parts = &m.design.parts;
    let mut holdings = None;
    for (_, rule, gate) in m.set.rules() {
        let mut add = |subject: &str, message: String| {
            out.push(Violation {
                rule: rule.id.clone(),
                gate,
                subject: subject.to_string(),
                message,
            });
        };
        let carrying = |carries: &[String]| -> Vec<(&Part, &Part, &Link)> {
            m.links
                .iter()
                .filter(|link| link.carries.as_ref().is_some_and(|c| carries.contains(c)))
                .filter_map(|link| {
                    let from = m.part(link.from.as_deref()?)?;
                    Some((from, m.part(link.to.as_deref()?)?, link))
                })
                .collect()
        };
        match &rule.form {
            Form::Restate | Form::Unknown => {}
            Form::Parts {
                matching,
                per,
                min,
                max,
            } => {
                let picked: Vec<&Part> = parts.iter().filter(|p| matches(m, matching, p)).collect();
                let Some(per) = per else {
                    let n = picked.len() as u64;
                    if let Some(fault) = count_fault(n, *min, *max) {
                        let message =
                            format!("has {n} part(s) matching {}, {fault}", matching.text());
                        add(&m.design.organization, message);
                    }
                    continue;
                };
                for holder in parts.iter().filter(|p| matches(m, per, p)) {
                    let inside = |p: &&&Part| {
                        p.name != holder.name
                            && blocks::PLACING
                                .iter()
                                .any(|f| m.names(p, f).contains(&holder.name))
                    };
                    let n = picked.iter().filter(inside).count() as u64;
                    if let Some(fault) = count_fault(n, *min, *max) {
                        let message =
                            format!("has {n} part(s) matching {}, {fault}", matching.text());
                        add(&holder.name, message);
                    }
                }
            }
            Form::Links {
                each,
                carries,
                direction,
                other,
                min,
                max,
            } => {
                let links = carrying(carries);
                for part in parts.iter().filter(|p| matches(m, each, p)) {
                    let n = links
                        .iter()
                        .filter(|(from, to, _)| {
                            let (this, that) = match direction {
                                Direction::In => (to, from),
                                Direction::Out => (from, to),
                            };
                            this.name == part.name
                                && other.as_ref().is_none_or(|o| matches(m, o, that))
                        })
                        .count() as u64;
                    if let Some(fault) = count_fault(n, *min, *max) {
                        let way = match direction {
                            Direction::In => "incoming",
                            Direction::Out => "outgoing",
                        };
                        let message = format!(
                            "has {n} {way} link(s) carrying {}, {fault}",
                            carries.join(" or ")
                        );
                        add(&part.name, message);
                    }
                }
            }
            Form::Forbid {
                carries,
                from,
                to,
                class,
                delegated,
            } => {
                for (source, target, link) in carrying(carries) {
                    if !(matches(m, from, source) && matches(m, to, target)) {
                        continue;
                    }
                    let mut message = format!(
                        "no link carrying {} may run from {} to {}",
                        carries.join(" or "),
                        from.text(),
                        to.text()
                    );
                    if let Some(class) = class {
                        let passed = link.text("class").and_then(|c| m.part(&c));
                        if !passed.is_some_and(|passed| matches(m, class, passed)) {
                            continue;
                        }
                        message += &format!(" passing a class matching {}", class.text());
                    }
                    add(&link.name(), message);
                }
                if !*delegated || !carries.iter().any(|c| c == "decides") {
                    continue;
                }
                let held = holdings.get_or_insert_with(|| m.holdings());
                for (_, receiver, link) in carrying(&["delegates".to_string()]) {
                    let Some(class) = link.text("class").and_then(|c| m.part(&c)) else {
                        continue;
                    };
                    let holds = held.contains_key(&(receiver.name.clone(), class.name.clone()));
                    if holds && matches(m, from, receiver) && matches(m, to, class) {
                        let message = format!(
                            "delegates `{}` to `{}`: no part matching {} may decide a class \
                             matching {}",
                            class.name,
                            receiver.name,
                            from.text(),
                            to.text()
                        );
                        add(&link.name(), message);
                    }
                }
            }
            Form::Separate { carries, to } => {
                let mut carried: BTreeMap<(&str, &str), BTreeSet<&str>> = BTreeMap::new();
                for (source, target, link) in carrying(carries) {
                    if to.as_ref().is_none_or(|to| matches(m, to, target)) {
                        carried
                            .entry((source.name.as_str(), target.name.as_str()))
                            .or_default()
                            .extend(link.carries.as_deref());
                    }
                }
                for ((source, target), names) in carried.iter().filter(|(_, n)| n.len() > 1) {
                    let names: Vec<&str> = names.iter().copied().collect();
                    let message = format!(
                        "carries {} to `{target}`; one part carries one of them to one target",
                        names.join(" and ")
                    );
                    add(source, message);
                }
            }
            Form::Within { carries, scope } => {
                for (source, target, link) in carrying(carries) {
                    let units = || m.unit_of(source).zip(m.unit_of(target));
                    let (together, word) = match scope {
                        Scope::Unit => (units().is_some_and(|(a, b)| a == b), "unit"),
                        Scope::Parent => (
                            units().is_some_and(|(a, b)| same_parent(m, &a, &b)),
                            "unit or under the same parent",
                        ),
                        Scope::Organization => (
                            m.organization_of(source)
                                .zip(m.organization_of(target))
                                .is_some_and(|(a, b)| a == b),
                            "organization",
                        ),
                    };
                    if !together {
                        add(
                            &link.name(),
                            format!("its two ends are not in the same {word}"),
                        );
                    }
                }
            }
            Form::Span { each, max, seats } => {
                let held = |p: &&Part| {
                    p.block() == Some("position") && each.as_ref().is_none_or(|e| matches(m, e, p))
                };
                for part in parts.iter().filter(held) {
                    let reporting = m.reporting_to(&part.name);
                    let (n, what) = if *seats {
                        (
                            reporting.iter().map(|p| m.seats(p)).sum::<i64>() as u64,
                            "seat(s)",
                        )
                    } else {
                        (reporting.len() as u64, "position(s)")
                    };
                    if n > *max {
                        add(
                            &part.name,
                            format!("{n} {what} report to it, more than max {max}"),
                        );
                    }
                }
            }
            Form::Depth { max } => {
                let reports = m.graph("reports_to");
                let reported_to: BTreeSet<&String> = reports.values().flatten().collect();
                for name in reports.keys().filter(|name| !reported_to.contains(name)) {
                    let depth = graph::longest(&reports, name) as u64;
                    if depth > *max {
                        let message = format!(
                            "its chain of `reports_to` has {depth} links, more than max {max}"
                        );
                        add(name, message);
                    }
                }
            }
            Form::Chain {
                each,
                carries,
                ends,
            } => {
                let graph = graph::graph(
                    carrying(carries)
                        .into_iter()
                        .map(|(from, to, _)| (from.name.as_str(), to.name.as_str())),
                );
                let what = carries.join(" or ");
                for part in parts.iter().filter(|p| matches(m, each, p)) {
                    match chain_ends(&graph, &part.name) {
                        Err(looping) => add(
                            &part.name,
                            format!(
                                "a chain of `{what}` closes a cycle through {}",
                                looping.join(", ")
                            ),
                        ),
                        Ok(found) => {
                            for end in found {
                                if m.part(&end).is_some_and(|p| matches(m, ends, p)) {
                                    continue;
                                }
                                let message = format!(
                                    "a chain of `{what}` ends at `{end}`, which matches no {}",
                                    ends.text()
                                );
                                add(&part.name, message);
                            }
                        }
                    }
                }
            }
            Form::Holders {
                each,
                min,
                max,
                distinct_from,
            } => {
                let Some(assignments) = m.assignments else {
                    continue;
                };
                let held = assignments.holders();
                let none = BTreeSet::new();
                let holders_of = |name: &str| held.get(name).unwrap_or(&none);
                for part in parts.iter().filter(|p| matches(m, each, p)) {
                    let holders = holders_of(&part.name);
                    if let Some(fault) = count_fault(holders.len() as u64, *min, *max) {
                        let message = format!("has {} holder(s), {fault}", holders.len());
                        add(&part.name, message);
                    }
                    let Some(apart) = distinct_from else { continue };
                    for other in parts.iter().filter(|o| o.name != part.name) {
                        if !matches(m, apart, other) {
                            continue;
                        }
                        for holder in holders.intersection(holders_of(&other.name)) {
                            let message = format!(
                                "holder `{holder}` also holds `{}`, which matches {}",
                                other.name,
                                apart.text()
                            );
                            add(&part.name, message);
                        }
                    }
                }
            }
            Form::Steps { each, first, then } => {
                let processes = parts
                    .iter()
                    .filter(|p| p.block() == Some("process") && matches(m, each, p));
                for process in processes {
                    let Some(Node::Seq(steps)) = process.get("steps") else {
                        continue;
                    };
                    for (at, step) in steps.iter().enumerate() {
                        let preceded = steps[..at].iter().any(|s| step_matches(m, first, s));
                        if preceded || !step_matches(m, then, step) {
                            continue;
                        }
                        let name = step.get("name").map_or("?".to_string(), Node::text);
                        let message = format!(
                            "step {} `{name}` matches {} and no step before it matches {}",
                            at + 1,
                            then.text(),
                            first.text()
                        );
                        add(&process.name, message);
                    }
                }
            }
            Form::Value {
                each,
                links,
                field,
                limits,
                required,
            } => {
                let read: Vec<(String, Option<Node>)> = match links {
                    Some(pick) => carrying(&pick.carries)
                        .into_iter()
                        .filter(|(from, to, _)| {
                            matches(m, &pick.from, from) && matches(m, &pick.to, to)
                        })
                        .map(|(_, _, link)| (link.name(), link.get(field).cloned()))
                        .collect(),
                    None => parts
                        .iter()
                        .filter(|p| matches(m, each, p))
                        .map(|part| (part.name.clone(), m.value(part, field)))
                        .collect(),
                };
                for (subject, value) in read {
                    match value {
                        None if *required => add(&subject, format!("states no `{field}`")),
                        None => {}
                        Some(value) => {
                            if let Some(fault) = limits.fault(&value) {
                                let message = format!("`{field}: {}` {fault}", value.text());
                                add(&subject, message);
                            }
                        }
                    }
                }
            }
        }
    }
    out
}
