//! A design drawn as a graph of its parts and links, as inline SVG, for `orgspec render`.
//!
//! The layout is fixed by the design alone, so the same design gives the same picture:
//!
//! - Six columns, left to right: the organization and its units; positions; roles; decision
//!   classes, forums, processes and policies; offerings, relationships, channels and
//!   agreements; every other part. An empty column is left out.
//! - The first column is the unit tree: each organization, then the units `in` it, depth first,
//!   each level indented and in the order of the names. A unit whose `in` names no part of that
//!   column starts a tree of its own.
//! - Each unit owns a band of rows, one per position `in` it: its positions stand beside it,
//!   by name, on a shaded band. Positions in no unit of the first column follow at the end.
//!   The parts of every other column stand by block, then by name.
//! - A link is a curve from the side of its `from` part that faces its `to` part, with an
//!   arrow head at `to`; between two parts of one column it bends out to the right. A link a
//!   default of the types added is dashed. A field of a part that names another part (a
//!   position's `role`, a forum's `convenes`, the role of a process step) is a dotted line; the
//!   `in` of a unit and of a position is the tree and the band instead.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// One part as it is drawn.
#[derive(Debug, Clone)]
pub struct Shape {
    pub name: String,
    pub block: String,
    pub kind: Option<String>,
    /// The `held_by` of a position, as the model reads it.
    pub held: Option<String>,
    /// The seats of a position.
    pub seats: Option<i64>,
    /// The part a unit or a position is `in`.
    pub parent: Option<String>,
    /// The part as written, for the tooltip.
    pub title: String,
    /// A part the shown step took away, drawn faint.
    pub ghost: bool,
}

/// One link as it is drawn.
#[derive(Debug, Clone)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub carries: String,
    /// `<from>-><to>:<carries>`, as a violation names the link.
    pub name: String,
    /// Added by a default of the types.
    pub default: bool,
    /// A field of `from` that names `to`, no link of the design; `carries` is the field.
    pub field: bool,
    pub title: String,
    /// A link the shown step took away, drawn faint.
    pub ghost: bool,
}

/// What is marked on the parts and links, by the name a violation gives them.
#[derive(Debug, Default)]
pub struct Marks {
    /// Violations that stand, one line each.
    pub findings: BTreeMap<String, Vec<String>>,
    /// Violations an exception valid on the day takes out of the gate, one line each.
    pub excepted: BTreeMap<String, Vec<String>>,
    /// Parts and links the shown step moves.
    pub moved: BTreeSet<String>,
}

const WIDTH: i64 = 210;
const HEIGHT: i64 = 38;
const GAP: i64 = 10;
const COLUMN_GAP: i64 = 130;
const MARGIN: i64 = 24;
const HEADING: i64 = 30;
const INDENT: i64 = 14;
/// Pixels a character of the 11 px monospace label takes, rounded up.
const CHAR: i64 = 7;

/// The headings of the six columns.
pub const COLUMNS: [&str; 6] = [
    "Organization and units",
    "Positions",
    "Roles",
    "Decisions, forums, processes",
    "Offerings and relationships",
    "Other parts",
];

/// The column a part of `block` stands in.
pub fn column(block: &str) -> usize {
    match block {
        "organization" | "unit" => 0,
        "position" => 1,
        "role" => 2,
        "decision_class" | "forum" | "process" | "policy" => 3,
        "offering" | "relationship" | "channel" | "agreement" => 4,
        _ => 5,
    }
}

#[derive(Debug, Clone, Copy)]
struct Place {
    column: usize,
    row: i64,
    x: i64,
    y: i64,
    w: i64,
}

/// Where every part stands.
#[derive(Debug, Default)]
pub struct Layout {
    at: BTreeMap<String, Place>,
    /// The x of each column that holds a part.
    columns: Vec<(usize, i64)>,
    /// The first row and the number of rows of each unit with positions.
    bands: Vec<(i64, i64)>,
    pub width: i64,
    pub height: i64,
}

/// Lays out the parts as the module documentation says.
pub fn layout(shapes: &[Shape]) -> Layout {
    let mut columns: Vec<Vec<(&str, i64)>> = vec![Vec::new(); COLUMNS.len()];
    let tree: BTreeSet<&str> = shapes
        .iter()
        .filter(|s| column(&s.block) == 0)
        .map(|s| s.name.as_str())
        .collect();
    let mut children: BTreeMap<&str, Vec<&Shape>> = BTreeMap::new();
    let mut roots: Vec<&Shape> = Vec::new();
    for shape in shapes.iter().filter(|s| column(&s.block) == 0) {
        match shape.parent.as_deref() {
            Some(parent) if parent != shape.name && tree.contains(parent) => {
                children.entry(parent).or_default().push(shape);
            }
            _ => roots.push(shape),
        }
    }
    let order = |a: &&Shape, b: &&Shape| {
        (a.block != "organization", &a.name).cmp(&(b.block != "organization", &b.name))
    };
    roots.sort_by(order);
    for list in children.values_mut() {
        list.sort_by(order);
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut stack: Vec<(&Shape, i64)> = roots.iter().rev().map(|s| (*s, 0)).collect();
    let mut rest: Vec<&Shape> = shapes.iter().filter(|s| column(&s.block) == 0).collect();
    rest.sort_by(order);
    loop {
        while let Some((shape, depth)) = stack.pop() {
            if !seen.insert(&shape.name) {
                continue;
            }
            columns[0].push((&shape.name, depth));
            if let Some(list) = children.get(shape.name.as_str()) {
                stack.extend(list.iter().rev().map(|s| (*s, depth + 1)));
            }
        }
        match rest.iter().find(|s| !seen.contains(s.name.as_str())) {
            Some(next) => stack.push((next, 0)),
            None => break,
        }
    }
    let mut positions: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut homeless: Vec<&str> = Vec::new();
    for shape in shapes.iter().filter(|s| column(&s.block) == 1) {
        match shape.parent.as_deref() {
            Some(unit) if tree.contains(unit) => {
                positions.entry(unit).or_default().push(&shape.name);
            }
            _ => homeless.push(&shape.name),
        }
    }
    for list in positions.values_mut() {
        list.sort_unstable();
    }
    homeless.sort_unstable();
    let mut placed: Vec<Vec<(&str, i64, i64)>> = vec![Vec::new(); COLUMNS.len()];
    let mut bands: Vec<(i64, i64)> = Vec::new();
    let mut row = 0;
    for (name, depth) in &columns[0] {
        placed[0].push((name, row, *depth));
        let held = positions.get(name).map_or(&[][..], Vec::as_slice);
        for (i, position) in held.iter().enumerate() {
            placed[1].push((position, row + i as i64, 0));
        }
        let band = held.len().max(1) as i64;
        if !held.is_empty() {
            bands.push((row, band));
        }
        row += band;
    }
    for (i, position) in homeless.iter().enumerate() {
        placed[1].push((position, row + i as i64, 0));
    }
    for (c, list) in placed.iter_mut().enumerate().skip(2) {
        let mut parts: Vec<&Shape> = shapes.iter().filter(|s| column(&s.block) == c).collect();
        parts.sort_by(|a, b| (&a.block, &a.name).cmp(&(&b.block, &b.name)));
        *list = parts
            .iter()
            .enumerate()
            .map(|(i, s)| (s.name.as_str(), i as i64, 0))
            .collect();
    }
    let mut out = Layout {
        bands,
        ..Layout::default()
    };
    let mut x = MARGIN;
    let mut rows = 0;
    for (c, list) in placed.iter().enumerate() {
        if list.is_empty() {
            continue;
        }
        out.columns.push((c, x));
        for (name, row, depth) in list {
            let row = *row;
            rows = rows.max(row + 1);
            let indent = (*depth).min(6) * INDENT;
            out.at.insert(
                (*name).to_string(),
                Place {
                    column: c,
                    row,
                    x: x + indent,
                    y: MARGIN + HEADING + row * (HEIGHT + GAP),
                    w: WIDTH - indent,
                },
            );
        }
        x += WIDTH + COLUMN_GAP;
    }
    out.width = (x - COLUMN_GAP + MARGIN).max(2 * MARGIN + WIDTH);
    out.height = MARGIN * 2 + HEADING + rows * (HEIGHT + GAP);
    out
}

/// Text for an element's content: `&`, `<` and `>` escaped, and `://` broken so that no file
/// of the site holds a URL.
pub fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace("://", "&#58;//")
}

/// Text for a quoted attribute value: as [`esc`] does, with quotes escaped and `>` kept.
pub fn attr(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
        .replace("://", "&#58;//")
}

/// A word that can stand in a class name.
pub fn class_word(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect()
}

fn clip(text: &str, width: i64) -> String {
    let fits = usize::try_from(((width - 14) / CHAR).max(4)).unwrap_or(4);
    if text.chars().count() <= fits {
        text.to_string()
    } else {
        let kept: String = text.chars().take(fits - 1).collect();
        format!("{kept}\u{2026}")
    }
}

fn marked(classes: &mut Vec<String>, name: &str, marks: &Marks) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(found) = marks.findings.get(name) {
        classes.push("finding".to_string());
        lines.extend(found.iter().cloned());
    }
    if let Some(excepted) = marks.excepted.get(name) {
        classes.push("excepted".to_string());
        lines.extend(excepted.iter().cloned());
    }
    if marks.moved.contains(name) {
        classes.push("moved".to_string());
    }
    lines
}

fn edge_path(out: &mut String, edge: &Edge, layout: &Layout, lane: i64, marks: &Marks) {
    let (Some(a), Some(b)) = (layout.at.get(&edge.from), layout.at.get(&edge.to)) else {
        return;
    };
    let shift = lane * 4;
    let (y1, y2) = (a.y + HEIGHT / 2 + shift, b.y + HEIGHT / 2 + shift);
    let (path, x2, dir) = if a.column == b.column {
        let (x1, x2) = (a.x + a.w, b.x + b.w);
        let bulge = 28 + ((a.row - b.row).abs() * 6).min(80) + lane * 6;
        (
            format!(
                "M{x1} {y1} C{} {y1} {} {y2} {x2} {y2}",
                x1 + bulge,
                x2 + bulge
            ),
            x2,
            -1,
        )
    } else {
        let (x1, x2, dir) = if a.column < b.column {
            (a.x + a.w, b.x, 1)
        } else {
            (a.x, b.x + b.w, -1)
        };
        let mid = (x1 + x2) / 2;
        (
            format!("M{x1} {y1} C{mid} {y1} {mid} {y2} {x2} {y2}"),
            x2,
            dir,
        )
    };
    let (kind, data) = if edge.field {
        ("field", "data-field")
    } else {
        ("link", "data-link")
    };
    let mut classes = vec![
        kind.to_string(),
        format!("carries-{}", class_word(&edge.carries)),
    ];
    if edge.default {
        classes.push("default".to_string());
    }
    if edge.ghost {
        classes.push("removed".to_string());
    }
    let lines = marked(&mut classes, &edge.name, marks);
    let mut title = edge.title.clone();
    for line in lines {
        title.push('\n');
        title.push_str(&line);
    }
    let base = x2 - dir * 8;
    let _ = writeln!(
        out,
        "<g class=\"{}\" {data}=\"{}\"><title>{}</title><path d=\"{path}\"/><path class=\"head\" d=\"M{x2} {y2} L{base} {} L{base} {} Z\"/></g>",
        classes.join(" "),
        attr(&edge.name),
        esc(&title),
        y2 - 4,
        y2 + 4
    );
}

fn subtitle(shape: &Shape) -> String {
    let mut text = match &shape.kind {
        Some(kind) => format!("{}: {kind}", shape.block),
        None => shape.block.clone(),
    };
    if let Some(seats) = shape.seats {
        let s = if seats == 1 { "" } else { "s" };
        let _ = write!(text, " \u{b7} {seats} seat{s}");
    }
    if let Some(held) = &shape.held {
        let _ = write!(text, " \u{b7} {held}");
    }
    text
}

fn part_box(out: &mut String, shape: &Shape, place: &Place, marks: &Marks) {
    let mut classes = vec![
        "part".to_string(),
        class_word(&shape.block),
        format!("column-{}", place.column),
    ];
    if let Some(held) = &shape.held {
        classes.push(format!("held-{}", class_word(held)));
    }
    if shape.ghost {
        classes.push("removed".to_string());
    }
    let lines = marked(&mut classes, &shape.name, marks);
    let mut title = shape.title.clone();
    for line in &lines {
        title.push('\n');
        title.push_str(line);
    }
    let (x, y, w) = (place.x, place.y, place.w);
    let _ = write!(
        out,
        "<g class=\"{}\" data-part=\"{}\"><title>{}</title><rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{HEIGHT}\" rx=\"5\"/><text class=\"name\" x=\"{}\" y=\"{}\">{}</text><text class=\"sub\" x=\"{}\" y=\"{}\">{}</text>",
        classes.join(" "),
        attr(&shape.name),
        esc(&title),
        x + 7,
        y + 15,
        esc(&clip(&shape.name, w)),
        x + 7,
        y + 30,
        esc(&clip(&subtitle(shape), w)),
    );
    if !lines.is_empty() {
        let (cx, cy) = (x + w, y);
        let _ = write!(
            out,
            "<circle class=\"badge\" cx=\"{cx}\" cy=\"{cy}\" r=\"9\"/><text class=\"badge\" x=\"{cx}\" y=\"{}\">{}</text>",
            cy + 4,
            lines.len()
        );
    }
    out.push_str("</g>\n");
}

/// The SVG of the parts and links: column headings, links under parts.
pub fn svg(layout: &Layout, shapes: &[Shape], edges: &[Edge], marks: &Marks) -> String {
    let mut out = format!(
        "<svg class=\"design\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\" role=\"img\">\n",
        w = layout.width,
        h = layout.height
    );
    for (c, x) in &layout.columns {
        let _ = writeln!(
            out,
            "<text class=\"heading\" x=\"{x}\" y=\"{}\">{}</text>",
            MARGIN + 12,
            esc(COLUMNS[*c])
        );
    }
    let band_x = |column: usize| {
        layout
            .columns
            .iter()
            .find(|(c, _)| *c == column)
            .map(|(_, x)| *x)
    };
    if let (Some(left), Some(right)) = (band_x(0), band_x(1)) {
        for (i, (row, rows)) in layout.bands.iter().enumerate() {
            let _ = writeln!(
                out,
                "<rect class=\"band band-{}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"6\"/>",
                i % 2,
                left - 8,
                MARGIN + HEADING + row * (HEIGHT + GAP) - GAP / 2,
                right + WIDTH - left + 16,
                rows * (HEIGHT + GAP)
            );
        }
    }
    let mut lanes: BTreeMap<(String, String), i64> = BTreeMap::new();
    for edge in edges {
        let key = if edge.from <= edge.to {
            (edge.from.clone(), edge.to.clone())
        } else {
            (edge.to.clone(), edge.from.clone())
        };
        let lane = lanes.entry(key).or_insert(0);
        edge_path(&mut out, edge, layout, *lane, marks);
        *lane += 1;
    }
    let mut drawn: Vec<(&Shape, &Place)> = shapes
        .iter()
        .filter_map(|s| layout.at.get(&s.name).map(|p| (s, p)))
        .collect();
    drawn.sort_by_key(|(_, p)| (p.column, p.row));
    for (shape, place) in drawn {
        part_box(&mut out, shape, place, marks);
    }
    out.push_str("</svg>\n");
    out
}
