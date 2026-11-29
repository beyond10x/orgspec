//! `orgspec render`: designs drawn into a static site that holds nothing but its own files.
//!
//! [`render`] reads the designs, their types, the assignments, the change and the simulation
//! and returns every page as text; [`write`] puts them into a directory. The pages load nothing:
//! the style is inline, the graph inline SVG, and the one script, the step slider of a
//! transition, inline too. Each page forbids every fetch in its content security policy. A text
//! that holds `://` is written with the colon escaped, so no file names a URL. A file is named
//! by its file name, never by its path: a path given on the command line is taken out of every
//! message of the checker too, a type file named by its path in its type directory. [`write`]
//! removes the pages an earlier render left and keeps every other file. The same inputs and
//! day give the same bytes.

use crate::assignments::Assignments;
use crate::blocks;
use crate::change::{self, Move};
use crate::check::{self, DesignReport};
use crate::design::{Design, Model};
use crate::draw::{self, Edge, Marks, Shape, attr, esc};
use crate::node::{self, Node};
use crate::rules;
use crate::simulate;
use crate::typeset::{TypePath, TypeSet, directory, type_dirs};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// What `orgspec render` reads.
#[derive(Debug, Default)]
pub struct Input {
    pub designs: Vec<PathBuf>,
    /// The directories of `--type-path`.
    pub type_path: Vec<PathBuf>,
    /// `ORGSPEC_TYPE_PATH`.
    pub env_type_path: Option<String>,
    pub assignments: Vec<PathBuf>,
    /// The JSON `orgspec change --json` printed, applied to the first design.
    pub transition: Option<PathBuf>,
    pub simulate: bool,
    /// The day the exceptions are read on, `YYYY-MM-DD`.
    pub today: String,
}

/// Every file of the site by its path in the site, with its text.
pub type Site = BTreeMap<String, String>;

/// One design as read, checked and drawn.
struct Drawn {
    report: DesignReport,
    design: Design,
    set_names: Vec<String>,
    shapes: Vec<Shape>,
    edges: Vec<Edge>,
    marks: Marks,
}

/// A design given on the command line.
struct Given {
    label: String,
    slug: String,
    doc: Node,
    dirs: Vec<PathBuf>,
    drawn: Drawn,
    kpis: Vec<KpiRow>,
    holders: BTreeMap<String, usize>,
}

struct KpiRow {
    id: String,
    types: Vec<String>,
    over: String,
    measures: String,
    unit: String,
    direction: String,
    target: String,
    summary: String,
    more: String,
}

fn file_name(file: &Path) -> String {
    file.file_name().map_or_else(
        || "design".to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn slug(text: &str) -> String {
    let word: String = text
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    word.trim_matches('-').to_string()
}

/// The part as written: its name, then each field.
fn part_title(name: &str, fields: &[(String, Node)]) -> String {
    let mut title = name.to_string();
    for (key, value) in fields {
        let _ = write!(title, "\n{key}: {}", value.text());
    }
    title
}

/// The parts and links of a model, as drawn.
fn view(model: &Model) -> (Vec<Shape>, Vec<Edge>) {
    let shapes = model
        .design
        .parts
        .iter()
        .map(|part| {
            let block = part.block().unwrap_or("?").to_string();
            let position = block == "position";
            Shape {
                name: part.name.clone(),
                kind: part.text("kind"),
                held: if position {
                    model.text(part, "held_by")
                } else {
                    None
                },
                seats: position.then(|| model.seats(part)),
                parent: if position || block == "unit" {
                    part.text("in")
                } else {
                    None
                },
                title: part_title(&part.name, &part.fields),
                ghost: false,
                block,
            }
        })
        .collect();
    let edges = model
        .links
        .iter()
        .filter_map(|link| {
            let mut title = link.name();
            for (key, value) in &link.fields {
                if !["from", "to", "carries"].contains(&key.as_str()) {
                    let _ = write!(title, "\n{key}: {}", value.text());
                }
            }
            if let Some(by) = &link.added_by {
                let _ = write!(title, "\nadded by the default {by}");
            }
            Some(Edge {
                from: link.from.clone()?,
                to: link.to.clone()?,
                carries: link.carries.clone().unwrap_or_else(|| "?".to_string()),
                name: link.name(),
                default: link.added_by.is_some(),
                field: false,
                title,
                ghost: false,
            })
        })
        .chain(field_edges(model))
        .collect();
    (shapes, edges)
}

/// Every field of a part that names another part, as an edge: the reference fields of the
/// part's block and the role of each process step. The `in` of a unit or a position is left
/// out; the layout shows it.
fn field_edges(model: &Model) -> Vec<Edge> {
    let mut edges = Vec::new();
    for part in &model.design.parts {
        let Some(block) = part.block() else {
            continue;
        };
        let Some(spec) = blocks::BLOCKS.iter().find(|b| b.name == block) else {
            continue;
        };
        let mut named: Vec<(String, String)> = Vec::new();
        for field in spec.fields {
            if field.name == "in" && (block == "unit" || block == "position") {
                continue;
            }
            match field.ty {
                blocks::Ty::Ref(_) | blocks::Ty::Refs(_) => {
                    for target in model.names(part, field.name) {
                        named.push((field.name.to_string(), target));
                    }
                }
                blocks::Ty::Steps => {
                    if let Some(Node::Seq(steps)) = model.value(part, field.name) {
                        for step in steps {
                            if let Some(role) = step.get("role").and_then(Node::scalar_text) {
                                named.push((field.name.to_string(), role));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let mut seen = BTreeSet::new();
        for (field, target) in named {
            if target == part.name || model.part(&target).is_none() || !seen.insert(target.clone())
            {
                continue;
            }
            let name = format!("{}.{field}->{target}", part.name);
            edges.push(Edge {
                from: part.name.clone(),
                to: target,
                carries: field.clone(),
                title: format!("{name}: the field `{field}` names the part"),
                name,
                default: false,
                field: true,
                ghost: false,
            });
        }
    }
    edges
}

fn marks(report: &DesignReport) -> Marks {
    let mut marks = Marks::default();
    for v in &report.violations {
        let note = if v.gate { "" } else { " (not gated)" };
        marks
            .findings
            .entry(v.subject.clone())
            .or_default()
            .push(format!("{}: {}{note}", v.rule, v.message));
    }
    for e in &report.excepted {
        marks
            .excepted
            .entry(e.subject.clone())
            .or_default()
            .push(format!(
                "{}: {} (excepted until {}: {})",
                e.rule, e.message, e.expires, e.reason
            ));
    }
    marks
}

/// The paths given on the command line, each with what a page writes in its place: a file by
/// its file name, a file on the type path by its path in its type directory.
#[derive(Debug, Default)]
struct Scrub {
    /// What is replaced and by what, the longest first.
    pairs: Vec<(String, String)>,
}

impl Scrub {
    fn new(input: &Input, dirs: &[Vec<PathBuf>]) -> Scrub {
        let forms = |path: &Path| -> Vec<String> {
            let mut forms = vec![path.display().to_string()];
            if let Ok(real) = std::fs::canonicalize(path) {
                forms.push(real.display().to_string());
            }
            forms
        };
        let mut pairs = Vec::new();
        let files = input
            .designs
            .iter()
            .chain(&input.assignments)
            .chain(&input.transition);
        for file in files {
            let name = file_name(file);
            pairs.extend(forms(file).into_iter().map(|shown| (shown, name.clone())));
        }
        let sep = std::path::MAIN_SEPARATOR_STR;
        for dir in dirs.iter().flatten().chain(&input.type_path) {
            for shown in forms(dir) {
                let trimmed = shown.trim_end_matches(std::path::MAIN_SEPARATOR);
                pairs.push((format!("{trimmed}{sep}"), String::new()));
            }
        }
        pairs.retain(|(from, _)| !from.is_empty() && from != sep);
        pairs.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.cmp(b)));
        pairs.dedup();
        Scrub { pairs }
    }

    fn text(&self, text: &str) -> String {
        self.pairs
            .iter()
            .fold(text.to_string(), |text, (from, to)| text.replace(from, to))
    }

    /// Every text of the report the checker wrote, without the paths.
    fn report(&self, report: &mut DesignReport) {
        for r in &mut report.refusals {
            r.subject = self.text(&r.subject);
            r.message = self.text(&r.message);
        }
        for v in &mut report.violations {
            v.subject = self.text(&v.subject);
            v.message = self.text(&v.message);
        }
        for e in &mut report.excepted {
            e.subject = self.text(&e.subject);
            e.message = self.text(&e.message);
        }
        report.assignments = report.assignments.as_deref().map(|a| self.text(a));
    }
}

/// Reads, checks and draws one design document. `label` names it in the report.
fn draw_doc(
    label: &str,
    doc: &Node,
    dirs: &[PathBuf],
    assignments: Option<&Assignments>,
    today: &str,
    scrub: &Scrub,
) -> Result<(Drawn, TypeSet), String> {
    let mut report = check::check_design_doc_on(label, doc, dirs, assignments, today)?;
    scrub.report(&mut report);
    let design = Design::read(doc)?;
    let named_by = format!("the design `{}`", design.organization);
    let resolution = TypePath::scan(dirs)?.resolve(&design.types, &named_by)?;
    let (shapes, edges) = {
        let mut model = Model::new(&design, &resolution.set);
        if resolution.refusals.is_empty() {
            rules::apply_defaults(&mut model);
        }
        view(&model)
    };
    let marks = marks(&report);
    Ok((
        Drawn {
            report,
            set_names: resolution.set.names(),
            design,
            shapes,
            edges,
            marks,
        },
        resolution.set,
    ))
}

/// The KPI catalogue of a set of types: every KPI of each type, the extended types first. An
/// entry that only sets a target sets it on the KPI of that id.
fn kpi_rows(set: &TypeSet) -> Result<Vec<KpiRow>, String> {
    const SHOWN: &[&str] = &[
        "id",
        "block",
        "of_kind",
        "measures",
        "unit",
        "direction",
        "target",
        "summary",
    ];
    let mut rows: Vec<KpiRow> = Vec::new();
    for t in &set.types {
        let doc = node::load(&t.file).map_err(|e| format!("type `{}`: {e}", t.name))?;
        let Some(Node::Seq(entries)) = doc.get("kpis") else {
            continue;
        };
        for entry in entries {
            let text = |key: &str| entry.get(key).map(Node::text).unwrap_or_default();
            let id = text("id");
            if let Some(row) = rows.iter_mut().find(|row| row.id == id) {
                row.types.push(t.name.clone());
                if entry.get("target").is_some() {
                    row.target = text("target");
                }
                continue;
            }
            let over = match (entry.get("block"), entry.get("of_kind")) {
                (Some(block), Some(kind)) => format!("{}: {}", block.text(), kind.text()),
                (Some(block), None) => block.text(),
                _ => String::new(),
            };
            let more: Vec<String> = entry
                .entries()
                .iter()
                .filter(|(key, _)| !SHOWN.contains(&key.as_str()))
                .map(|(key, value)| format!("{key}: {}", value.text()))
                .collect();
            rows.push(KpiRow {
                types: vec![t.name.clone()],
                over,
                measures: text("measures"),
                unit: text("unit"),
                direction: text("direction"),
                target: text("target"),
                summary: text("summary"),
                more: more.join("; "),
                id,
            });
        }
    }
    Ok(rows)
}

/// A move list of a change: the moves and its steps, as `orgspec change --json` prints them.
struct Transition {
    label: String,
    moves: Vec<Move>,
    /// The steps, each the indexes of its moves.
    steps: Vec<Vec<usize>>,
    ordered: bool,
    /// What blocks the change, one line each.
    blocked: Vec<String>,
    /// The accepted violations the last design keeps, one line each.
    kept: Vec<String>,
}

fn violation_line(value: &Value) -> String {
    let text = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or("");
    let mut line = format!("{} {} {}", text("rule"), text("subject"), text("message"));
    if let Some(moves) = value.get("moves").and_then(Value::as_array) {
        let numbers: Vec<String> = moves.iter().map(Value::to_string).collect();
        let _ = write!(line, " (by move {})", numbers.join(", "));
    }
    line
}

fn read_transition(file: &Path) -> Result<Transition, String> {
    let at = |e: String| format!("{}: {e}", file.display());
    let text = std::fs::read_to_string(file).map_err(|e| at(e.to_string()))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| at(format!("not the JSON of orgspec change: {e}")))?;
    let moves = value
        .get("moves")
        .and_then(Value::as_array)
        .ok_or_else(|| at("not the JSON of orgspec change: no list `moves`".to_string()))?
        .iter()
        .enumerate()
        .map(|(i, entry)| Move::from_json(entry).map_err(|e| at(format!("moves[{i}]: {e}"))))
        .collect::<Result<Vec<_>, _>>()?;
    let steps_value = value
        .get("steps")
        .or_else(|| value.get("applied"))
        .cloned()
        .unwrap_or(Value::Array(Vec::new()));
    let mut steps = Vec::new();
    for (k, step) in steps_value.as_array().into_iter().flatten().enumerate() {
        let numbers = step
            .as_array()
            .ok_or_else(|| at(format!("steps[{k}]: expected a list of move numbers")))?;
        let mut indexes = Vec::new();
        for number in numbers {
            match number.as_u64().map(|n| n as usize) {
                Some(n) if (1..=moves.len()).contains(&n) => indexes.push(n - 1),
                _ => {
                    return Err(at(format!(
                        "steps[{k}]: {number} is no number of a move (1 to {})",
                        moves.len()
                    )));
                }
            }
        }
        steps.push(indexes);
    }
    let lines = |key: &str| -> Vec<String> {
        value
            .get(key)
            .and_then(Value::as_array)
            .map(|items| items.iter().map(violation_line).collect())
            .unwrap_or_default()
    };
    Ok(Transition {
        label: file_name(file),
        ordered: value.get("ordered").and_then(Value::as_bool) == Some(true),
        blocked: lines("blocked"),
        kept: lines("kept"),
        moves,
        steps,
    })
}

/// Reads every input, checks and draws each design, and returns the pages of the site. Fails,
/// naming the file, when an input cannot be read.
pub fn render(input: &Input) -> Result<Site, String> {
    if input.designs.is_empty() {
        return Err("no design to render".to_string());
    }
    let mut read = Vec::new();
    for file in &input.assignments {
        read.push(Assignments::load(file)?);
    }
    let type_dirs_of: Vec<Vec<PathBuf>> = input
        .designs
        .iter()
        .map(|file| {
            let beside = directory(file).join("..").join("types");
            type_dirs(
                &input.type_path,
                input.env_type_path.as_deref(),
                Path::new(""),
                Some(&beside),
            )
        })
        .collect();
    let scrub = Scrub::new(input, &type_dirs_of);
    let mut given: Vec<Given> = Vec::new();
    let mut used: BTreeSet<usize> = BTreeSet::new();
    for ((i, file), dirs) in input.designs.iter().enumerate().zip(type_dirs_of) {
        let at = |e: String| format!("{}: {e}", file.display());
        let doc = node::load(file).map_err(at)?;
        let design = Design::read(&doc).map_err(at)?;
        let assignment = read
            .iter()
            .position(|a| a.organization == design.organization);
        if let Some(a) = assignment {
            used.insert(a);
        }
        let label = file_name(file);
        let stem = file.file_stem().map_or_else(
            || "design".to_string(),
            |s| s.to_string_lossy().into_owned(),
        );
        let (drawn, set) = draw_doc(
            &label,
            &doc,
            &dirs,
            assignment.map(|a| &read[a]),
            &input.today,
            &scrub,
        )
        .map_err(at)?;
        let kpis = kpi_rows(&set).map_err(at)?;
        let holders = assignment
            .map(|a| {
                read[a]
                    .holders()
                    .into_iter()
                    .map(|(position, holders)| (position.to_string(), holders.len()))
                    .collect()
            })
            .unwrap_or_default();
        given.push(Given {
            slug: format!("design-{}-{}", i + 1, slug(&stem)),
            label,
            doc,
            dirs,
            drawn,
            kpis,
            holders,
        });
    }
    if let Some((_, unused)) = read.iter().enumerate().find(|(i, _)| !used.contains(i)) {
        return Err(format!(
            "{}: assigns the positions of `{}`, and no design given is of that organization",
            unused.file.display(),
            unused.organization
        ));
    }
    let simulation = if input.simulate {
        Some(simulation_page(input, &given)?)
    } else {
        None
    };
    let transition = match &input.transition {
        None => None,
        Some(file) => {
            let mut read = read_transition(file)?;
            for line in read.blocked.iter_mut().chain(read.kept.iter_mut()) {
                *line = scrub.text(line);
            }
            Some((read, file))
        }
    };
    let mut site = Site::new();
    let stages = match &transition {
        None => Vec::new(),
        Some((transition, file)) => {
            let first = &given[0];
            let assignment = read
                .iter()
                .find(|a| a.organization == first.drawn.design.organization);
            stages(first, transition, assignment, &input.today, &scrub)
                .map_err(|e| format!("{}: {e}", file.display()))?
        }
    };
    let nav = nav(&given, input.simulate, transition.is_some());
    site.insert(
        "index.html".to_string(),
        index_page(
            &given,
            &nav,
            &input.today,
            transition.as_ref().map(|t| &t.0),
        ),
    );
    for g in &given {
        site.insert(
            format!("{}.html", g.slug),
            design_page(g, &nav, &input.today),
        );
    }
    if let Some(page) = simulation {
        site.insert(
            "simulate.html".to_string(),
            html("Simulation", &nav, &page, false),
        );
    }
    if let Some((transition, _)) = &transition {
        for (name, page) in step_pages(&given[0], transition, &stages, &nav, &input.today) {
            site.insert(name, page);
        }
    }
    Ok(site)
}

/// Whether a file of that name is a page `orgspec render` writes: `index.html`,
/// `simulate.html`, `design-*.html` and `step-*.html`.
pub fn is_page(name: &str) -> bool {
    let html = |prefix: &str| name.starts_with(prefix) && name.ends_with(".html");
    name == "index.html" || name == "simulate.html" || html("design-") || html("step-")
}

/// Writes every file of the site under `out`, making the directories it needs. A page an
/// earlier render left in `out` that this site does not have is removed first; every other
/// file stays.
pub fn write(site: &Site, out: &Path) -> Result<(), String> {
    if out.is_dir() {
        let entries = std::fs::read_dir(out).map_err(|e| format!("{}: {e}", out.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", out.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let file = entry.file_type().is_ok_and(|t| t.is_file());
            if file && is_page(&name) && !site.contains_key(&name) {
                let path = entry.path();
                std::fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
    }
    for (name, text) in site {
        let path = out.join(name);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// The designs of a transition: the first design, then the design after each step.
fn stages(
    first: &Given,
    transition: &Transition,
    assignment: Option<&Assignments>,
    today: &str,
    scrub: &Scrub,
) -> Result<Vec<Drawn>, String> {
    let draw = |label: &str, doc: &Node| -> Result<Drawn, String> {
        Ok(draw_doc(label, doc, &first.dirs, assignment, today, scrub)?.0)
    };
    let mut stages = vec![draw(&first.label, &first.doc)?];
    let mut doc = first.doc.clone();
    for (k, step) in transition.steps.iter().enumerate() {
        let moves: Vec<Move> = step.iter().map(|&i| transition.moves[i].clone()).collect();
        doc = change::apply(&doc, &moves).map_err(|e| {
            format!(
                "step {} does not fit the design {}: {e}",
                k + 1,
                first.label
            )
        })?;
        let label = format!("{} after step {}", first.label, k + 1);
        stages.push(draw(&label, &doc)?);
    }
    Ok(stages)
}

const CSS: &str = "
:root { color-scheme: light; font-family: system-ui, sans-serif; color: #0f172a; }
body { margin: 0; background: #ffffff; }
nav { padding: 10px 24px; background: #f1f5f9; border-bottom: 1px solid #cbd5e1; }
nav a { margin-right: 16px; color: #1d4ed8; }
main { padding: 8px 24px 40px; }
h1 { font-size: 1.5rem; } h2 { font-size: 1.15rem; margin-top: 2rem; }
table { border-collapse: collapse; margin: 8px 0; font-size: 0.9rem; }
th, td { border: 1px solid #cbd5e1; padding: 4px 8px; text-align: left; vertical-align: top; }
thead th, th[scope=col] { background: #f1f5f9; }
td.number { text-align: right; font-variant-numeric: tabular-nums; }
code { font-family: ui-monospace, monospace; }
.graph { overflow: auto; border: 1px solid #cbd5e1; background: #ffffff; max-height: 80vh; }
svg.design { display: block; font-family: ui-monospace, monospace; }
svg .heading { font-size: 12px; font-weight: 600; fill: #334155; }
rect.band { fill: #f8fafc; stroke: none; }
rect.band-1 { fill: #f1f5f9; }
.part rect { fill: #ffffff; stroke: #94a3b8; stroke-width: 1.5; }
.part.organization rect, .part.unit rect { fill: #e2e8f0; stroke: #334155; }
.part.role rect { fill: #fdf4ff; stroke: #a21caf; }
.part.held-human rect { fill: #e0f2fe; stroke: #0369a1; }
.part.held-agent rect { fill: #ede9fe; stroke: #6d28d9; }
.part.held-mixed rect { fill: #fef3c7; stroke: #b45309; }
.part.held-service rect { fill: #ccfbf1; stroke: #0f766e; }
.part text.name { font-size: 11px; font-weight: 600; fill: #0f172a; }
.part text.sub { font-size: 10px; fill: #475569; }
.part.excepted rect { stroke: #d97706; stroke-width: 3; stroke-dasharray: 6 3; }
.part.finding rect { stroke: #dc2626; stroke-width: 3; stroke-dasharray: none; }
.part.moved rect { stroke: #2563eb; stroke-width: 4; }
.part.removed { opacity: 0.45; }
.part.removed rect { stroke-dasharray: 4 3; }
circle.badge { fill: #dc2626; }
.excepted circle.badge { fill: #d97706; }
.finding circle.badge { fill: #dc2626; }
text.badge { font-size: 10px; font-weight: 700; fill: #ffffff; text-anchor: middle; }
.link path, .field path { fill: none; stroke: #94a3b8; stroke-width: 1.3; }
.link path.head, .field path.head { fill: #94a3b8; stroke: none; }
.field path { stroke: #cbd5e1; stroke-dasharray: 2 3; }
.field path.head { fill: #cbd5e1; }
.link.carries-reports_to path { stroke: #334155; }
.link.carries-reports_to path.head { fill: #334155; }
.link.carries-decides path, .link.carries-delegates path { stroke: #7c3aed; }
.link.carries-decides path.head, .link.carries-delegates path.head { fill: #7c3aed; }
.link.default path { stroke-dasharray: 5 4; }
.link.excepted path { stroke: #d97706; stroke-width: 2.5; }
.link.finding path { stroke: #dc2626; stroke-width: 2.5; }
.link.moved path { stroke: #2563eb; stroke-width: 3.5; }
.link.excepted path.head { fill: #d97706; } .link.finding path.head { fill: #dc2626; }
.link.moved path.head { fill: #2563eb; }
.link path.head, .field path.head { stroke-dasharray: none; stroke-width: 0; }
.link.removed, .field.removed { opacity: 0.45; }
ul.legend { list-style: none; padding: 0; display: flex; flex-wrap: wrap; gap: 6px 18px; font-size: 0.85rem; }
.swatch { display: inline-block; width: 16px; height: 12px; margin-right: 6px; vertical-align: middle; background: #ffffff; border: 2px solid #94a3b8; border-radius: 3px; }
.swatch.held-human { background: #e0f2fe; border-color: #0369a1; }
.swatch.held-agent { background: #ede9fe; border-color: #6d28d9; }
.swatch.held-mixed { background: #fef3c7; border-color: #b45309; }
.swatch.held-service { background: #ccfbf1; border-color: #0f766e; }
.swatch.unit { background: #e2e8f0; border-color: #334155; }
.swatch.role { background: #fdf4ff; border-color: #a21caf; }
.swatch.finding { border-color: #dc2626; }
.swatch.excepted { border-color: #d97706; border-style: dashed; }
.swatch.moved { border-color: #2563eb; }
.swatch.line { height: 0; border-width: 2px 0 0; border-radius: 0; background: none; }
.swatch.reports { border-color: #334155; } .swatch.decides { border-color: #7c3aed; }
.swatch.default { border-top-style: dashed; } .swatch.field { border-color: #cbd5e1; border-top-style: dotted; }
tr.finding td:first-child { border-left: 4px solid #dc2626; }
tr.excepted td:first-child { border-left: 4px solid #d97706; }
tr.moved { background: #dbeafe; } tr.done { color: #475569; } tr.pending { color: #94a3b8; }
.slider { display: flex; align-items: center; gap: 12px; margin: 12px 0; }
.slider input { width: min(480px, 60vw); }
.valid { color: #15803d; } .invalid { color: #b91c1c; }
";

const SLIDER: &str = "(function () {
  var slider = document.getElementById('step');
  var shown = document.getElementById('step-shown');
  slider.addEventListener('input', function () { shown.textContent = slider.value; });
  slider.addEventListener('change', function () {
    window.location.href = 'step-' + slider.value + '.html';
  });
})();";

/// A page of the site: the policy that forbids every fetch, the style, the navigation and
/// `body`. With `script` the page carries the step slider's script.
fn html(title: &str, nav: &str, body: &str, script: bool) -> String {
    let script_src = if script { "'unsafe-inline'" } else { "'none'" };
    let mut page = format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; script-src {script_src}; form-action 'none'; base-uri 'none'\">\n\
<meta name=\"referrer\" content=\"no-referrer\">\n<title>{}</title>\n<style>{CSS}</style>\n</head>\n<body>\n<nav>{nav}</nav>\n<main>\n{body}</main>\n",
        esc(title)
    );
    if script {
        let _ = writeln!(page, "<script>\n{SLIDER}\n</script>");
    }
    page.push_str("</body>\n</html>\n");
    page
}

fn nav(given: &[Given], simulate: bool, transition: bool) -> String {
    let mut nav = "<a href=\"index.html\">Designs</a>".to_string();
    for g in given {
        let _ = write!(
            nav,
            "<a href=\"{}.html\">{}</a>",
            attr(&g.slug),
            esc(&g.drawn.design.organization)
        );
    }
    if simulate {
        nav.push_str("<a href=\"simulate.html\">Simulation</a>");
    }
    if transition {
        nav.push_str("<a href=\"step-0.html\">Transition</a>");
    }
    nav
}

fn verdict(report: &DesignReport) -> String {
    if !report.refusals.is_empty() {
        return format!(
            "<span class=\"invalid\">types refused, {} refusal(s)</span>",
            report.refusals.len()
        );
    }
    let gated = report.violations.iter().filter(|v| v.gate).count();
    let open = report.violations.len() - gated;
    let (class, word) = if report.valid {
        ("valid", "valid")
    } else {
        ("invalid", "not valid")
    };
    format!(
        "<span class=\"{class}\">{word}</span>: {gated} gated violation(s), {open} not gated, {} excepted",
        report.excepted.len()
    )
}

fn index_page(given: &[Given], nav: &str, today: &str, transition: Option<&Transition>) -> String {
    let mut body = String::from("<h1>Designs</h1>\n");
    let _ = writeln!(
        body,
        "<p>Checked with the exceptions valid on {}. Each page draws one design as a graph of its parts and links.</p>",
        esc(today)
    );
    body.push_str("<table>\n<thead><tr><th scope=\"col\">Design</th><th scope=\"col\">Organization</th><th scope=\"col\">Types</th><th scope=\"col\">Parts</th><th scope=\"col\">Links</th><th scope=\"col\">Check</th></tr></thead>\n<tbody>\n");
    for g in given {
        let r = &g.drawn.report;
        let _ = writeln!(
            body,
            "<tr><td><a href=\"{}.html\">{}</a></td><td>{}</td><td>{}</td><td class=\"number\">{}</td><td class=\"number\">{}</td><td>{}</td></tr>",
            attr(&g.slug),
            esc(&g.label),
            esc(&r.organization),
            esc(&g.drawn.design.types.join(" + ")),
            r.parts,
            r.links,
            verdict(r)
        );
    }
    body.push_str("</tbody>\n</table>\n");
    if nav.contains("simulate.html") {
        body.push_str("<p><a href=\"simulate.html\">The simulation</a>: the decision and work readings of the designs side by side.</p>\n");
    }
    if let Some(t) = transition {
        let _ = writeln!(
            body,
            "<p><a href=\"step-0.html\">The transition</a> of {} by {}: {} move(s) in {} step(s).</p>",
            esc(&given[0].label),
            esc(&t.label),
            t.moves.len(),
            t.steps.len()
        );
    }
    html("Designs", nav, &body, false)
}

fn legend(moved: bool) -> String {
    let mut items = vec![
        ("swatch held-human", "position held by humans"),
        ("swatch held-agent", "held by agents"),
        ("swatch held-mixed", "held by humans and agents"),
        ("swatch held-service", "held by a service"),
        ("swatch unit", "organization or unit"),
        ("swatch role", "role"),
        ("swatch", "other part"),
        ("swatch finding", "a violation stands"),
        ("swatch excepted", "excepted on the day"),
        ("swatch line reports", "reports_to"),
        ("swatch line decides", "decides, delegates"),
        ("swatch line default", "added by a default"),
        ("swatch line field", "a field names the part"),
    ];
    if moved {
        items.push(("swatch moved", "moved in this step"));
    }
    let mut out = String::from("<ul class=\"legend\">\n");
    for (class, text) in items {
        let _ = writeln!(out, "<li><span class=\"{class}\"></span>{text}</li>");
    }
    out.push_str("</ul>\n");
    out
}

fn findings_table(report: &DesignReport, drawn: &BTreeSet<String>) -> String {
    let mut out = String::from("<h2 id=\"findings\">Findings</h2>\n");
    if !report.refusals.is_empty() {
        out.push_str("<p>The types of the design are refused; it is not checked.</p>\n<ul>\n");
        for r in &report.refusals {
            let _ = writeln!(
                out,
                "<li><code>{}</code> <code>{}</code> {}</li>",
                esc(r.refusal),
                esc(&r.subject),
                esc(&r.message)
            );
        }
        out.push_str("</ul>\n");
        return out;
    }
    if report.violations.is_empty() && report.excepted.is_empty() {
        out.push_str("<p>No rule is violated.</p>\n");
    } else {
        out.push_str("<table>\n<thead><tr><th scope=\"col\">Rule</th><th scope=\"col\">Subject</th><th scope=\"col\">Message</th><th scope=\"col\">Standing</th></tr></thead>\n<tbody>\n");
        let subject = |name: &str| {
            let note = if drawn.contains(name) {
                ""
            } else {
                " (not drawn)"
            };
            format!("<code>{}</code>{note}", esc(name))
        };
        for v in &report.violations {
            let standing = if v.gate { "gated" } else { "not gated" };
            let _ = writeln!(
                out,
                "<tr class=\"finding\"><td><code>{}</code></td><td>{}</td><td>{}</td><td>{standing}</td></tr>",
                esc(&v.rule),
                subject(&v.subject),
                esc(&v.message)
            );
        }
        for e in &report.excepted {
            let _ = writeln!(
                out,
                "<tr class=\"excepted\"><td><code>{}</code></td><td>{}</td><td>{}</td><td>excepted until {}: {}</td></tr>",
                esc(&e.rule),
                subject(&e.subject),
                esc(&e.message),
                esc(&e.expires),
                esc(&e.reason)
            );
        }
        out.push_str("</tbody>\n</table>\n");
    }
    if !report.unread.is_empty() {
        let _ = writeln!(
            out,
            "<p>Not read without an assignments document: {}.</p>",
            report
                .unread
                .iter()
                .map(|r| format!("<code>{}</code>", esc(r)))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
    out
}

fn kpi_table(given: &Given) -> String {
    let mut out = String::from("<h2 id=\"kpis\">KPI catalogue of the types</h2>\n");
    let _ = writeln!(
        out,
        "<p>The KPIs of {}, the extended types first.</p>",
        esc(&given.drawn.set_names.join(" + "))
    );
    if given.kpis.is_empty() {
        out.push_str("<p>The types name no KPI.</p>\n");
        return out;
    }
    out.push_str("<table>\n<thead><tr><th scope=\"col\">KPI</th><th scope=\"col\">Type</th><th scope=\"col\">Over</th><th scope=\"col\">Measures</th><th scope=\"col\">Unit</th><th scope=\"col\">Direction</th><th scope=\"col\">Target</th><th scope=\"col\">Owners</th><th scope=\"col\">Summary</th><th scope=\"col\">More</th></tr></thead>\n<tbody>\n");
    for row in &given.kpis {
        let owners = given
            .drawn
            .report
            .owners
            .get(&row.id)
            .map(|o| o.join(", "))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "<tr id=\"kpi-{}\"><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            attr(&row.id),
            esc(&row.id),
            esc(&row.types.join(", ")),
            esc(&row.over),
            esc(&row.measures),
            esc(&row.unit),
            esc(&row.direction),
            esc(&row.target),
            esc(&owners),
            esc(&row.summary),
            esc(&row.more)
        );
    }
    out.push_str("</tbody>\n</table>\n");
    out
}

fn drawn_names(shapes: &[Shape], edges: &[Edge]) -> BTreeSet<String> {
    shapes
        .iter()
        .map(|s| s.name.clone())
        .chain(edges.iter().map(|e| e.name.clone()))
        .collect()
}

fn with_holders(shapes: &[Shape], holders: &BTreeMap<String, usize>) -> Vec<Shape> {
    shapes
        .iter()
        .cloned()
        .map(|mut shape| {
            if let Some(n) = holders.get(&shape.name) {
                let _ = write!(shape.title, "\nholders assigned: {n}");
            }
            shape
        })
        .collect()
}

fn header(drawn: &Drawn, label: &str, today: &str) -> String {
    let r = &drawn.report;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<p><code>{}</code>, types {} (held to {}), {} parts, {} links. Check on {}: {}.</p>",
        esc(label),
        esc(&drawn.design.types.join(" + ")),
        esc(&drawn.set_names.join(" + ")),
        r.parts,
        r.links,
        esc(today),
        verdict(r)
    );
    out
}

fn design_page(given: &Given, nav: &str, today: &str) -> String {
    let drawn = &given.drawn;
    let mut body = format!("<h1>{}</h1>\n", esc(&drawn.design.organization));
    if let Some(summary) = given.doc.get("summary").and_then(Node::scalar_text) {
        let _ = writeln!(body, "<p>{}</p>", esc(&summary));
    }
    body.push_str(&header(drawn, &given.label, today));
    body.push_str(&legend(false));
    let shapes = with_holders(&drawn.shapes, &given.holders);
    let layout = draw::layout(&shapes);
    let _ = writeln!(
        body,
        "<div class=\"graph\">\n{}</div>",
        draw::svg(&layout, &shapes, &drawn.edges, &drawn.marks)
    );
    body.push_str(&findings_table(
        &drawn.report,
        &drawn_names(&drawn.shapes, &drawn.edges),
    ));
    body.push_str(&kpi_table(given));
    html(&drawn.design.organization, nav, &body, false)
}

fn simulation_page(input: &Input, given: &[Given]) -> Result<String, String> {
    let designs = input
        .designs
        .iter()
        .map(|file| simulate::Design::load(file))
        .collect::<Result<Vec<_>, _>>()?;
    let routes = simulate::routes_of(&designs);
    let comparison = simulate::compare(&designs, &routes, &[], simulate::Load::default())?;
    let labels: Vec<String> = given
        .iter()
        .map(|g| {
            let stem = g.label.trim_end_matches(".yaml").to_string();
            if given
                .iter()
                .filter(|o| o.label.trim_end_matches(".yaml") == stem)
                .count()
                > 1
            {
                g.slug.clone()
            } else {
                stem
            }
        })
        .collect();
    let table = |rows: &[(String, Vec<String>)]| -> String {
        let mut out = String::from("<table>\n<thead><tr><th scope=\"col\">Reading</th>");
        for label in &labels {
            let _ = write!(out, "<th scope=\"col\">{}</th>", esc(label));
        }
        out.push_str("</tr></thead>\n<tbody>\n");
        for (name, cells) in rows.iter().skip(1) {
            let _ = write!(out, "<tr><th scope=\"row\">{}</th>", esc(name));
            for cell in cells {
                let _ = write!(out, "<td class=\"number\">{}</td>", esc(cell));
            }
            out.push_str("</tr>\n");
        }
        out.push_str("</tbody>\n</table>\n");
        out
    };
    let load = comparison.load;
    let mut body = String::from("<h1>Simulation</h1>\n");
    let _ = writeln!(
        body,
        "<p>The decision-queue model and the work model of <code>orgspec simulate</code> under one load, one column per design: {} requests a day, {} minutes of handling, {} days, seed {}. Each design runs the route its example page opens with.</p>",
        load.requests_per_day, load.handling_minutes, load.days, load.seed
    );
    body.push_str("<h2>Decision readings</h2>\n");
    body.push_str(&table(&comparison.decision_rows()));
    if let Some(work) = comparison.work_load {
        body.push_str("<h2>Work readings</h2>\n");
        let _ = writeln!(
            body,
            "<p>{} work items a day at each process, {} minutes a step for a human, {} days, seed {}.</p>",
            work.items_per_day, work.step_minutes, work.days, work.seed
        );
        body.push_str(&table(&comparison.work_rows()));
    }
    Ok(body)
}

fn step_pages(
    first: &Given,
    transition: &Transition,
    stages: &[Drawn],
    nav: &str,
    today: &str,
) -> Vec<(String, String)> {
    let count = transition.steps.len();
    let step_of: BTreeMap<usize, usize> = transition
        .steps
        .iter()
        .enumerate()
        .flat_map(|(k, step)| step.iter().map(move |&i| (i, k + 1)))
        .collect();
    let mut pages = Vec::new();
    for (k, stage) in stages.iter().enumerate() {
        let drawn = stage;
        let mut shapes = drawn.shapes.clone();
        let mut edges = drawn.edges.clone();
        let mut marks = marks(&drawn.report);
        if k > 0 {
            let before = &stages[k - 1];
            let now: BTreeSet<&str> = shapes.iter().map(|s| s.name.as_str()).collect();
            let gone: Vec<Shape> = before
                .shapes
                .iter()
                .filter(|s| !now.contains(s.name.as_str()))
                .cloned()
                .map(|mut s| {
                    s.ghost = true;
                    s
                })
                .collect();
            let linked: BTreeSet<&str> = edges.iter().map(|e| e.name.as_str()).collect();
            let cut: Vec<Edge> = before
                .edges
                .iter()
                .filter(|e| !linked.contains(e.name.as_str()))
                .cloned()
                .map(|mut e| {
                    e.ghost = true;
                    e
                })
                .collect();
            shapes.extend(gone);
            edges.extend(cut);
            for &i in &transition.steps[k - 1] {
                marks.moved.extend(transition.moves[i].touches());
            }
        }
        let mut body = format!(
            "<h1>Transition of {}: step {k} of {count}</h1>\n",
            esc(&drawn.design.organization)
        );
        let _ = writeln!(
            body,
            "<div class=\"slider\"><label for=\"step\">Step</label><input type=\"range\" id=\"step\" min=\"0\" max=\"{count}\" value=\"{k}\" step=\"1\"><output id=\"step-shown\" for=\"step\">{k}</output>"
        );
        if k > 0 {
            let _ = write!(body, "<a href=\"step-{}.html\">previous</a>", k - 1);
        }
        if k < count {
            let _ = write!(body, "<a href=\"step-{}.html\">next</a>", k + 1);
        }
        body.push_str("</div>\n");
        let state = if k == 0 {
            format!(
                "The design as {} gives it, before the first step.",
                esc(&first.label)
            )
        } else {
            format!("The design after step {k}; the moves of this step are highlighted.")
        };
        let _ = writeln!(
            body,
            "<p>{state} The moves are {} of {}.</p>",
            esc(&transition.label),
            if transition.ordered {
                "an order in which every step passes the check"
            } else {
                "no order that passes; the steps shown pass, the next one is blocked"
            }
        );
        body.push_str(&header(drawn, &first.label, today));
        body.push_str(&legend(true));
        let _ = writeln!(
            body,
            "<div class=\"graph\">\n{}</div>",
            draw::svg(&draw::layout(&shapes), &shapes, &edges, &marks)
        );
        body.push_str("<h2 id=\"moves\">Moves</h2>\n<table>\n<thead><tr><th scope=\"col\">Move</th><th scope=\"col\">Step</th><th scope=\"col\">What</th></tr></thead>\n<tbody>\n");
        for (i, m) in transition.moves.iter().enumerate() {
            let step = step_of.get(&i).copied();
            let class = match step {
                Some(s) if s == k => "move moved",
                Some(s) if s < k => "move done",
                _ => "move pending",
            };
            let _ = writeln!(
                body,
                "<tr class=\"{class}\" data-move=\"{}\"><td class=\"number\">{}</td><td class=\"number\">{}</td><td><code>{}</code></td></tr>",
                i + 1,
                i + 1,
                step.map_or_else(|| "-".to_string(), |s| s.to_string()),
                esc(&m.text())
            );
        }
        body.push_str("</tbody>\n</table>\n");
        if k == count && !transition.blocked.is_empty() {
            body.push_str("<h2>Blocked</h2>\n<ul>\n");
            for line in &transition.blocked {
                let _ = writeln!(body, "<li>{}</li>", esc(line));
            }
            body.push_str("</ul>\n");
        }
        if k == count && !transition.kept.is_empty() {
            body.push_str("<h2>Accepted violations the last design keeps</h2>\n<ul>\n");
            for line in &transition.kept {
                let _ = writeln!(body, "<li>{}</li>", esc(line));
            }
            body.push_str("</ul>\n");
        }
        body.push_str(&findings_table(
            &drawn.report,
            &drawn_names(&drawn.shapes, &drawn.edges),
        ));
        pages.push((
            format!("step-{k}.html"),
            html(
                &format!("{}: step {k}", drawn.design.organization),
                nav,
                &body,
                true,
            ),
        ));
    }
    pages
}
