//! The two checks and their reports: a design against the structural rules and its types, and a
//! type against the types it extends.

use crate::assignments::Assignments;
use crate::blocks;
use crate::design::{self, Design, Model};
use crate::graph;
use crate::node::{self, Node};
use crate::rules;
use crate::structure;
use crate::types::{self, Refusal};
use crate::typeset::TypePath;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub use crate::design::{day_of, is_day};

/// One violation of a rule by a part or a link of a design.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Violation {
    pub rule: String,
    /// Whether the rule is a gate: a gate must count 0 for the design to be valid.
    pub gate: bool,
    pub subject: String,
    pub message: String,
}

/// A violation that an exception of the design takes out of the gate until it expires.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Excepted {
    pub rule: String,
    /// Whether the rule is a gate; an excepted violation is not gated either way.
    pub gate: bool,
    pub subject: String,
    pub message: String,
    pub reason: String,
    /// The last day the exception holds.
    pub expires: String,
}

#[derive(Debug, Default, Serialize)]
pub struct Measures {
    pub positions: usize,
    pub seats: i64,
    pub agent_seats: f64,
    pub units: usize,
    pub span_max: usize,
    pub reporting_depth_max: usize,
    pub subjects: usize,
    pub subjects_with_accountable: usize,
}

/// What `orgspec check` says about one design.
#[derive(Debug, Serialize)]
pub struct DesignReport {
    pub file: String,
    pub organization: String,
    /// The types as the design names them.
    #[serde(skip)]
    pub declared: Vec<String>,
    /// The types the design is held to: what it names and everything they extend, `base` first.
    pub types: Vec<String>,
    pub parts: usize,
    /// The links the design wrote and the links its defaults added.
    pub links: usize,
    pub valid: bool,
    pub violations: Vec<Violation>,
    /// The violations an exception that has not expired takes out of the gate.
    pub excepted: Vec<Excepted>,
    /// Why the design's types are refused; the design is not checked then.
    pub refusals: Vec<Refusal>,
    /// The count of every structural rule and every rule of the types.
    pub kpis: BTreeMap<String, usize>,
    /// For every default, the links it added.
    pub defaults: BTreeMap<String, Vec<String>>,
    /// For every KPI of the types that names an owner, the positions its owner selector picks.
    pub owners: BTreeMap<String, Vec<String>>,
    /// The assignments document read beside the design, if any.
    pub assignments: Option<String>,
    /// The `holders` rules that were not read because no assignments document was given.
    pub unread: Vec<String>,
    pub measures: Measures,
}

/// What `orgspec type check` says about one type.
#[derive(Debug, Serialize)]
pub struct TypeReport {
    pub file: String,
    #[serde(rename = "type")]
    pub name: String,
    /// The type and everything it extends, `base` first.
    pub types: Vec<String>,
    pub kinds: usize,
    pub links: usize,
    pub rules: usize,
    pub defaults: usize,
    pub kpis: usize,
    /// Every rule a design of the type is gated by: the structural rules in their order, then
    /// the gated rules of the set in the order of their ids.
    pub gated_rules: Vec<String>,
    pub valid: bool,
    pub refusals: Vec<Refusal>,
}

fn refusal_lines(refusals: &[Refusal]) -> Vec<String> {
    refusals
        .iter()
        .map(|r| format!("{} {} {}", r.refusal, r.subject, r.message))
        .collect()
}

impl DesignReport {
    /// 0 when the design is valid, 1 when a gate counts a violation or a type is refused.
    pub fn exit_code(&self) -> u8 {
        u8::from(!self.valid)
    }

    /// One line per refusal or violation, then the summary line.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = refusal_lines(&self.refusals);
        let head = format!(
            "orgspec check: {}: type {}",
            self.file,
            self.declared.join("+")
        );
        if !self.refusals.is_empty() {
            lines.push(format!(
                "{head} refused, {} refusal(s)",
                self.refusals.len()
            ));
            return lines;
        }
        for v in &self.violations {
            let note = if v.gate { "" } else { " (not gated)" };
            lines.push(format!("{} {} {}{note}", v.rule, v.subject, v.message));
        }
        for e in &self.excepted {
            lines.push(format!(
                "{} {} {} (excepted until {}: {})",
                e.rule, e.subject, e.message, e.expires, e.reason
            ));
        }
        let excepted = if self.excepted.is_empty() {
            String::new()
        } else {
            format!(", {} excepted", self.excepted.len())
        };
        let gated = self.violations.iter().filter(|v| v.gate);
        let gates: BTreeSet<&str> = gated.clone().map(|v| v.rule.as_str()).collect();
        let unread = if self.unread.is_empty() {
            String::new()
        } else {
            format!(
                ", {} holders rule(s) not read: no assignments",
                self.unread.len()
            )
        };
        lines.push(format!(
            "{head}, {} parts, {} links, {} violation(s) in {} gate(s), {} not gated{excepted}{unread}",
            self.parts,
            self.links,
            gated.count(),
            gates.len(),
            self.violations.iter().filter(|v| !v.gate).count()
        ));
        lines
    }
}

impl TypeReport {
    /// 0 when the type is accepted, 1 when it is refused.
    pub fn exit_code(&self) -> u8 {
        u8::from(!self.valid)
    }

    /// One line per refusal, then the summary line.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = refusal_lines(&self.refusals);
        let head = format!("orgspec type check: {}: type {}", self.file, self.name);
        lines.push(if self.valid {
            format!(
                "{head}, set {}, {} kinds, {} links, {} rules, {} defaults, {} kpis, 0 refusals",
                self.types.join("+"),
                self.kinds,
                self.links,
                self.rules,
                self.defaults,
                self.kpis
            )
        } else {
            format!("{head} refused, {} refusal(s)", self.refusals.len())
        });
        lines
    }
}

/// Reads a document and holds it to `format`.
fn load(file: &Path, format: &str) -> Result<Node, String> {
    let doc = node::load(file)?;
    match doc.get("format").map(Node::text) {
        None => Err("missing key `format`".to_string()),
        Some(found) if found != format => {
            Err(format!("unknown format `{found}`, expected `{format}`"))
        }
        Some(_) => Ok(doc),
    }
}

fn measures(m: &Model) -> Measures {
    let of = |block: &'static str| {
        m.design
            .parts
            .iter()
            .filter(move |p| p.block() == Some(block))
    };
    let reports = m.graph("reports_to");
    let accountable: BTreeSet<&str> = m.carrying("accountable").map(|(_, to, _)| to).collect();
    let subjects = || {
        m.design
            .parts
            .iter()
            .filter(|p| p.block().is_some_and(|b| blocks::SUBJECTS.contains(&b)))
    };
    Measures {
        positions: of("position").count(),
        seats: of("position").map(|p| m.seats(p)).sum(),
        agent_seats: of("position").map(|p| m.agent_seats(p)).sum(),
        units: of("unit").count(),
        span_max: of("position")
            .map(|p| m.reporting_to(&p.name).len())
            .max()
            .unwrap_or(0),
        reporting_depth_max: reports
            .keys()
            .map(|name| graph::longest(&reports, name))
            .max()
            .unwrap_or(0),
        subjects: subjects().count(),
        subjects_with_accountable: subjects()
            .filter(|p| accountable.contains(p.name.as_str()))
            .count(),
    }
}

/// Today by the system clock, in UTC, written `YYYY-MM-DD`.
pub fn today() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    day_of(i64::try_from(seconds / 86_400).unwrap_or(0))
}

/// Checks the design in `file` with the types found in `dirs`. Fails when the design or one of
/// its types cannot be read.
pub fn check_design(file: &Path, dirs: &[PathBuf]) -> Result<DesignReport, String> {
    check_design_with(file, dirs, None)
}

/// Checks the design as [`check_design`] does, with who holds its positions. Fails as well when
/// the assignments are for another organization. Its exceptions are read on [`today`].
pub fn check_design_with(
    file: &Path,
    dirs: &[PathBuf],
    assignments: Option<&Assignments>,
) -> Result<DesignReport, String> {
    check_design_on(file, dirs, assignments, &today())
}

/// Checks the design as [`check_design_with`] does, with its exceptions read on the day
/// `today` (`YYYY-MM-DD`).
pub fn check_design_on(
    file: &Path,
    dirs: &[PathBuf],
    assignments: Option<&Assignments>,
    today: &str,
) -> Result<DesignReport, String> {
    let doc = load(file, design::FORMAT)?;
    check_design_doc_on(&file.display().to_string(), &doc, dirs, assignments, today)
}

/// Splits violations into those that stand and those that an exception of the design takes out
/// of the gate: one that names the rule and the subject, whose rule is a rule of the design's
/// types, and that expires on `today` or later.
pub fn except(m: &Model, found: Vec<Violation>, today: &str) -> (Vec<Violation>, Vec<Excepted>) {
    let rules: BTreeSet<&str> = m
        .set
        .rules()
        .into_iter()
        .map(|(_, rule, _)| rule.id.as_str())
        .collect();
    let mut kept = Vec::new();
    let mut excepted = Vec::new();
    for v in found {
        let cover = m.design.exceptions.iter().find(|e| {
            e.rule == v.rule
                && e.subject == v.subject
                && rules.contains(e.rule.as_str())
                && e.expires.as_str() >= today
        });
        match cover {
            Some(e) => excepted.push(Excepted {
                rule: v.rule,
                gate: v.gate,
                subject: v.subject,
                message: v.message,
                reason: e.reason.clone(),
                expires: e.expires.clone(),
            }),
            None => kept.push(v),
        }
    }
    (kept, excepted)
}

/// Applies the defaults of the model's types and every rule to it: the links each default
/// added, and every violation, sorted. The one check of a design that [`check_design_with`]
/// and `orgspec change` run.
pub fn violations(model: &mut Model) -> (BTreeMap<String, Vec<String>>, Vec<Violation>) {
    let defaults = rules::apply_defaults(model);
    let mut found = structure::check(model);
    found.extend(rules::check(model));
    found.sort();
    (defaults, found)
}

/// Checks a design document that is already read, as [`check_design_with`] checks a file;
/// `file` names it in the report.
pub fn check_design_doc(
    file: &str,
    doc: &Node,
    dirs: &[PathBuf],
    assignments: Option<&Assignments>,
) -> Result<DesignReport, String> {
    check_design_doc_on(file, doc, dirs, assignments, &today())
}

/// Checks a design document as [`check_design_doc`] does, with its exceptions read on the day
/// `today` (`YYYY-MM-DD`).
pub fn check_design_doc_on(
    file: &str,
    doc: &Node,
    dirs: &[PathBuf],
    assignments: Option<&Assignments>,
    today: &str,
) -> Result<DesignReport, String> {
    let design = Design::read(doc)?;
    let named_by = format!("the design `{}`", design.organization);
    let resolution = TypePath::scan(dirs)?.resolve(&design.types, &named_by)?;
    if let Some(read) = assignments
        && read.organization != design.organization
    {
        return Err(format!(
            "{} assigns the positions of `{}`, not of `{}`",
            read.file.display(),
            read.organization,
            design.organization
        ));
    }
    let mut model = Model::new(&design, &resolution.set);
    model.assignments = assignments;
    let mut report = DesignReport {
        file: file.to_string(),
        organization: design.organization.clone(),
        declared: design.types.clone(),
        types: resolution.set.names(),
        parts: design.parts.len(),
        links: design.links.len(),
        valid: false,
        violations: Vec::new(),
        excepted: Vec::new(),
        refusals: resolution.refusals.clone(),
        kpis: BTreeMap::new(),
        defaults: BTreeMap::new(),
        owners: BTreeMap::new(),
        assignments: assignments.map(|a| a.file.display().to_string()),
        unread: Vec::new(),
        measures: Measures::default(),
    };
    if !report.refusals.is_empty() {
        report.measures = measures(&model);
        return Ok(report);
    }
    let (defaults, found) = violations(&mut model);
    report.defaults = defaults;
    report.owners = structure::kpi_owners(&model)
        .into_iter()
        .map(|(_, kpi, positions)| (kpi.id.clone(), positions))
        .collect();
    (report.violations, report.excepted) = except(&model, found, today);
    report.links = model.links.len();
    let type_rules = resolution.set.rules();
    if assignments.is_none() {
        report.unread = type_rules
            .iter()
            .filter(|(_, rule, _)| matches!(rule.form, crate::types::Form::Holders { .. }))
            .map(|(_, rule, _)| rule.id.clone())
            .collect();
        report.unread.sort();
    }
    let ids = structure::RULES
        .iter()
        .copied()
        .chain(type_rules.iter().map(|(_, rule, _)| rule.id.as_str()));
    for id in ids {
        if report.unread.iter().any(|u| u == id) {
            continue;
        }
        let count = report.violations.iter().filter(|v| v.rule == id).count();
        report.kpis.insert(id.to_string(), count);
    }
    report.valid = !report.violations.iter().any(|v| v.gate);
    report.measures = measures(&model);
    Ok(report)
}

/// Checks the type in `file` with the types found in `dirs`. Fails when the type or one it
/// extends cannot be read.
pub fn check_type(file: &Path, dirs: &[PathBuf]) -> Result<TypeReport, String> {
    let doc = load(file, types::FORMAT)?;
    let name = doc
        .get("type")
        .and_then(Node::as_str)
        .ok_or("missing key `type`")?
        .to_string();
    let mut path = TypePath::scan(dirs)?;
    path.add(file)?;
    let resolution = path.resolve(std::slice::from_ref(&name), "the command")?;
    let own = resolution.set.types.iter().find(|t| t.name == name);
    let count = |of: fn(&types::TypeDoc) -> usize| own.map_or(0, of);
    let gated: BTreeSet<String> = resolution
        .set
        .rules()
        .into_iter()
        .filter(|(_, _, gate)| *gate)
        .map(|(_, rule, _)| rule.id.clone())
        .collect();
    let gated_rules = structure::RULES
        .iter()
        .map(|r| (*r).to_string())
        .chain(gated)
        .collect();
    Ok(TypeReport {
        gated_rules,
        file: file.display().to_string(),
        types: resolution.set.names(),
        kinds: count(|t| t.kinds.len()),
        links: count(|t| t.links.len()),
        rules: count(|t| t.rules.len()),
        defaults: count(|t| t.defaults.len()),
        kpis: count(|t| t.kpis.len()),
        valid: resolution.refusals.is_empty(),
        refusals: resolution.refusals,
        name,
    })
}
