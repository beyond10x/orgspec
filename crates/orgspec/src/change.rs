//! A change between two revisions of a design (`org.change`, `blocks/11-composition/change.yaml`):
//! the moves that turn one `orgspec-organization/1` document into another, and an order of steps
//! in which every design between the two passes the check `orgspec check` runs.
//!
//! - [`diff`] derives the moves from two documents and [`apply`] applies them: for every pair of
//!   revisions of one design, `apply(a, diff(a, b))` is `b` by [`same`].
//! - [`steps`] puts the moves that pass only together into one step.
//! - [`plan`] searches an order of the steps, depth first, and runs at most `bound` checks.
//!   [`plan_accepting`] searches one in which the designs may break [`accepted`] violations.
//!
//! A part is the same part when it has the same name; a renamed part is removed and added. A
//! link is the same link when every field is the same; a link whose target alone changed is
//! re-linked. The header of a document (`origin`, `summary`) is no move, and two documents that
//! name two organizations or two lists of types are no change.

use crate::check::Violation;
use crate::design::Design;
use crate::node::Node;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// The most designs one search of [`plan`] checks, the first and the last included. The search
/// stops there and says so. A check of the largest example design takes about 0.5 ms in a debug
/// build, so the bound holds a search to about 5 s; `design/building-blocks.md` § "A change
/// between two revisions" states the measured times.
pub const MAX_CHECKS: usize = 10_000;

/// The fields of a link that name a part.
const LINK_REFS: &[&str] = &["from", "to", "scope", "class", "via"];

/// One move of a change. A move keeps what it replaces, so it is applied only to a design in
/// which the replaced value is still there.
#[derive(Debug, Clone, PartialEq)]
pub enum Move {
    /// A part that only the second design has, with its fields.
    AddPart {
        part: String,
        fields: Node,
    },
    /// A part that only the first design has, with its fields.
    RemovePart {
        part: String,
        fields: Node,
    },
    /// The part's `in` changes: it lies in another part.
    RehomePart {
        part: String,
        from: Option<Node>,
        to: Option<Node>,
    },
    /// A position's `held_by` changes: humans, agents, both or a service hold its seats.
    ChangeHolder {
        part: String,
        from: Option<Node>,
        to: Option<Node>,
    },
    /// Any other field of a part changes, its `block` included. Absent, the field is not written.
    SetField {
        part: String,
        field: String,
        from: Option<Node>,
        to: Option<Node>,
    },
    AddLink {
        link: Node,
    },
    RemoveLink {
        link: Node,
    },
    /// The link keeps its `from`, `carries` and other fields and gets the target `to`.
    RelinkLink {
        link: Node,
        to: Node,
    },
    PutOnBorder {
        part: String,
    },
    TakeOffBorder {
        part: String,
    },
}

fn shown(value: &Option<Node>) -> String {
    value
        .as_ref()
        .map_or_else(|| "(none)".to_string(), Node::text)
}

/// `<from>-><to>:<carries>`, then the other fields of the link.
fn link_text(link: &Node) -> String {
    let end = |key: &str| {
        link.get(key)
            .and_then(Node::scalar_text)
            .unwrap_or_else(|| "?".to_string())
    };
    let rest: Vec<String> = link
        .entries()
        .iter()
        .filter(|(key, _)| !["from", "to", "carries"].contains(&key.as_str()))
        .map(|(key, value)| format!("{key}: {}", value.text()))
        .collect();
    let mut text = format!("{}->{}:{}", end("from"), end("to"), end("carries"));
    if !rest.is_empty() {
        text.push_str(&format!(" {{{}}}", rest.join(", ")));
    }
    text
}

fn optional(value: &Option<Node>) -> Value {
    value.as_ref().map_or(Value::Null, Node::json)
}

impl Move {
    /// The operation, as `org.change.Operation` names it, in snake case.
    pub fn operation(&self) -> &'static str {
        match self {
            Move::AddPart { .. } => "add_part",
            Move::RemovePart { .. } => "remove_part",
            Move::RehomePart { .. } => "rehome_part",
            Move::ChangeHolder { .. } => "change_holder",
            Move::SetField { .. } => "set_field",
            Move::AddLink { .. } => "add_link",
            Move::RemoveLink { .. } => "remove_link",
            Move::RelinkLink { .. } => "relink_link",
            Move::PutOnBorder { .. } => "put_on_border",
            Move::TakeOffBorder { .. } => "take_off_border",
        }
    }

    /// The move on one line: the operation, then what it moves.
    pub fn text(&self) -> String {
        let what = match self {
            Move::AddPart { part, fields } | Move::RemovePart { part, fields } => {
                format!("{part} {}", fields.text())
            }
            Move::RehomePart { part, from, to } => {
                format!("{part}: in {} -> {}", shown(from), shown(to))
            }
            Move::ChangeHolder { part, from, to } => {
                format!("{part}: held_by {} -> {}", shown(from), shown(to))
            }
            Move::SetField {
                part,
                field,
                from,
                to,
            } => format!("{part}: {field} {} -> {}", shown(from), shown(to)),
            Move::AddLink { link } | Move::RemoveLink { link } => link_text(link),
            Move::RelinkLink { link, to } => format!("{} to {}", link_text(link), to.text()),
            Move::PutOnBorder { part } | Move::TakeOffBorder { part } => part.clone(),
        };
        format!("{} {what}", self.operation())
    }

    /// The move as JSON: `move` is the operation, the other keys what it moves.
    pub fn json(&self) -> Value {
        let mut out = match self {
            Move::AddPart { part, fields } | Move::RemovePart { part, fields } => {
                json!({ "part": part, "fields": fields.json() })
            }
            Move::RehomePart { part, from, to } | Move::ChangeHolder { part, from, to } => {
                json!({ "part": part, "from": optional(from), "to": optional(to) })
            }
            Move::SetField {
                part,
                field,
                from,
                to,
            } => {
                json!({ "part": part, "field": field, "from": optional(from), "to": optional(to) })
            }
            Move::AddLink { link } | Move::RemoveLink { link } => json!({ "link": link.json() }),
            Move::RelinkLink { link, to } => json!({ "link": link.json(), "new_to": to.json() }),
            Move::PutOnBorder { part } | Move::TakeOffBorder { part } => json!({ "part": part }),
        };
        out["move"] = Value::from(self.operation());
        out
    }

    /// Reads a move as [`Move::json`] writes it. Fails, naming the key, when the value is no
    /// such move.
    pub fn from_json(value: &Value) -> Result<Move, String> {
        let operation = value
            .get("move")
            .and_then(Value::as_str)
            .ok_or("a move has no operation `move`")?;
        let text = |key: &str| -> Result<String, String> {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| format!("{operation}: missing `{key}`"))
        };
        let node = |key: &str| -> Result<Node, String> {
            value
                .get(key)
                .map(Node::from_json)
                .ok_or_else(|| format!("{operation}: missing `{key}`"))
        };
        let optional = |key: &str| match value.get(key) {
            None | Some(Value::Null) => None,
            Some(v) => Some(Node::from_json(v)),
        };
        Ok(match operation {
            "add_part" => Move::AddPart {
                part: text("part")?,
                fields: node("fields")?,
            },
            "remove_part" => Move::RemovePart {
                part: text("part")?,
                fields: node("fields")?,
            },
            "rehome_part" => Move::RehomePart {
                part: text("part")?,
                from: optional("from"),
                to: optional("to"),
            },
            "change_holder" => Move::ChangeHolder {
                part: text("part")?,
                from: optional("from"),
                to: optional("to"),
            },
            "set_field" => Move::SetField {
                part: text("part")?,
                field: text("field")?,
                from: optional("from"),
                to: optional("to"),
            },
            "add_link" => Move::AddLink {
                link: node("link")?,
            },
            "remove_link" => Move::RemoveLink {
                link: node("link")?,
            },
            "relink_link" => Move::RelinkLink {
                link: node("link")?,
                to: node("new_to")?,
            },
            "put_on_border" => Move::PutOnBorder {
                part: text("part")?,
            },
            "take_off_border" => Move::TakeOffBorder {
                part: text("part")?,
            },
            other => return Err(format!("unknown move `{other}`")),
        })
    }

    /// The parts and links the move touches: a part by its name, a link as
    /// `<from>-><to>:<carries>`; a re-linked link before and after.
    pub fn touches(&self) -> Vec<String> {
        let name = |link: &Node| {
            let end = |key: &str| {
                link.get(key)
                    .and_then(Node::scalar_text)
                    .unwrap_or_else(|| "?".to_string())
            };
            format!("{}->{}:{}", end("from"), end("to"), end("carries"))
        };
        match self {
            Move::AddPart { part, .. }
            | Move::RemovePart { part, .. }
            | Move::RehomePart { part, .. }
            | Move::ChangeHolder { part, .. }
            | Move::SetField { part, .. }
            | Move::PutOnBorder { part }
            | Move::TakeOffBorder { part } => vec![part.clone()],
            Move::AddLink { link } | Move::RemoveLink { link } => vec![name(link)],
            Move::RelinkLink { link, to } => {
                let mut after = link.clone();
                set_key(&mut after, "to", to.clone());
                vec![name(link), name(&after)]
            }
        }
    }

    /// The place of the operation in the order the search tries steps in: parts are added
    /// first and removed last, a link is added before a link is removed.
    fn rank(&self) -> u8 {
        match self {
            Move::AddPart { .. } => 0,
            Move::PutOnBorder { .. } => 1,
            Move::AddLink { .. } => 2,
            Move::RelinkLink { .. } => 3,
            Move::RehomePart { .. } => 4,
            Move::ChangeHolder { .. } => 5,
            Move::SetField { .. } => 6,
            Move::RemoveLink { .. } => 7,
            Move::TakeOffBorder { .. } => 8,
            Move::RemovePart { .. } => 9,
        }
    }

    /// The names the move writes into the design and the names it takes out of it.
    fn names(&self) -> (BTreeSet<String>, BTreeSet<String>) {
        let one = |part: &str| BTreeSet::from([part.to_string()]);
        let with = |part: &str, value: &Option<Node>| {
            let mut names = one(part);
            if let Some(value) = value {
                texts(value, &mut names);
            }
            names
        };
        let all = |node: &Node| {
            let mut names = BTreeSet::new();
            texts(node, &mut names);
            names
        };
        match self {
            Move::AddPart { fields, .. } => (all(fields), BTreeSet::new()),
            Move::RemovePart { fields, .. } => (BTreeSet::new(), all(fields)),
            Move::RehomePart { part, from, to }
            | Move::ChangeHolder { part, from, to }
            | Move::SetField { part, from, to, .. } => (with(part, to), with(part, from)),
            Move::AddLink { link } => (link_names(link), BTreeSet::new()),
            Move::RemoveLink { link } => (BTreeSet::new(), link_names(link)),
            Move::RelinkLink { link, to } => {
                let mut after = link.clone();
                set_key(&mut after, "to", to.clone());
                (link_names(&after), link_names(link))
            }
            Move::PutOnBorder { part } => (one(part), BTreeSet::new()),
            Move::TakeOffBorder { part } => (BTreeSet::new(), one(part)),
        }
    }
}

/// Every scalar inside a value, as text: the names a part's fields may hold.
fn texts(node: &Node, out: &mut BTreeSet<String>) {
    match node {
        Node::Map(entries) => entries.iter().for_each(|(_, v)| texts(v, out)),
        Node::Seq(items) => items.iter().for_each(|v| texts(v, out)),
        Node::Null => {}
        scalar => {
            out.insert(scalar.text());
        }
    }
}

fn link_names(link: &Node) -> BTreeSet<String> {
    LINK_REFS
        .iter()
        .filter_map(|key| link.get(key).and_then(Node::scalar_text))
        .collect()
}

/// The value with the keys of every map in order of their names, so that two maps written in
/// two orders compare equal.
fn canonical(node: &Node) -> Node {
    match node {
        Node::Map(entries) => {
            let mut sorted: Vec<(String, Node)> = entries
                .iter()
                .map(|(k, v)| (k.clone(), canonical(v)))
                .collect();
            sorted.sort_by(|a, b| a.0.cmp(&b.0));
            Node::Map(sorted)
        }
        Node::Seq(items) => Node::Seq(items.iter().map(canonical).collect()),
        other => other.clone(),
    }
}

fn parts(doc: &Node) -> &[(String, Node)] {
    doc.get("parts").map_or(&[], Node::entries)
}

fn links(doc: &Node) -> &[Node] {
    match doc.get("links") {
        Some(Node::Seq(items)) => items,
        _ => &[],
    }
}

fn border(doc: &Node) -> Vec<String> {
    match doc.get("border") {
        Some(Node::Seq(items)) => items.iter().map(Node::text).collect(),
        _ => Vec::new(),
    }
}

/// What two documents are compared by: the organization, the types, the parts, the links and
/// the border, each in an order of its own.
fn shape(doc: &Node) -> Vec<String> {
    let types = match doc.get("type") {
        None | Some(Node::Null) => vec!["base".to_string()],
        Some(Node::Seq(items)) => items.iter().map(Node::text).collect(),
        Some(one) => vec![one.text()],
    };
    let mut parts: Vec<String> = parts(doc)
        .iter()
        .map(|(name, fields)| format!("{name} {:?}", canonical(fields)))
        .collect();
    parts.sort();
    let mut links: Vec<String> = links(doc)
        .iter()
        .map(|link| format!("{:?}", canonical(link)))
        .collect();
    links.sort();
    let mut border = border(doc);
    border.sort();
    let mut out = vec![
        format!("{:?}", doc.get("organization").map(Node::text)),
        format!("{types:?}"),
    ];
    out.push(format!("parts {}", parts.len()));
    out.extend(parts);
    out.push(format!("links {}", links.len()));
    out.extend(links);
    out.push(format!("border {border:?}"));
    out
}

/// Whether two documents describe the same design: the same organization, types, parts, links
/// and border. The order of parts, of links, of border entries and of the keys of a map, and
/// the header (`origin`, `summary`) do not count.
pub fn same(a: &Node, b: &Node) -> bool {
    shape(a) == shape(b)
}

fn field_moves(part: &str, before: &Node, after: &Node) -> Vec<Move> {
    let mut keys: Vec<&str> = after.entries().iter().map(|(k, _)| k.as_str()).collect();
    for (key, _) in before.entries() {
        if !keys.contains(&key.as_str()) {
            keys.push(key);
        }
    }
    let mut moves = Vec::new();
    for key in keys {
        let (from, to) = (before.get(key).cloned(), after.get(key).cloned());
        if from.as_ref().map(canonical) == to.as_ref().map(canonical) {
            continue;
        }
        let part = part.to_string();
        moves.push(match key {
            "in" => Move::RehomePart { part, from, to },
            "held_by" => Move::ChangeHolder { part, from, to },
            _ => Move::SetField {
                part,
                field: key.to_string(),
                from,
                to,
            },
        });
    }
    moves
}

/// The link without its target, for pairing a removed link with an added one.
fn without_target(link: &Node) -> Node {
    Node::Map(
        canonical(link)
            .entries()
            .iter()
            .filter(|(key, _)| key != "to")
            .cloned()
            .collect(),
    )
}

/// The moves from `from` to `to`: parts added, fields changed, links added, re-linked and
/// removed, border entries put and taken, parts removed. Fails when a document is no design or
/// when the two name two organizations or two lists of types.
pub fn diff(from: &Node, to: &Node) -> Result<Vec<Move>, String> {
    let a = Design::read(from).map_err(|e| format!("the first design: {e}"))?;
    let b = Design::read(to).map_err(|e| format!("the second design: {e}"))?;
    if a.organization != b.organization {
        return Err(format!(
            "the designs describe two organizations, `{}` and `{}`; a change runs between two revisions of one design",
            a.organization, b.organization
        ));
    }
    if a.types != b.types {
        return Err(format!(
            "the designs name two lists of types, {} and {}; a change keeps the types of the design",
            a.types.join("+"),
            b.types.join("+")
        ));
    }
    let (before, after) = (parts(from), parts(to));
    let mut added = Vec::new();
    let mut changed = Vec::new();
    for (name, fields) in after {
        match before.iter().find(|(n, _)| n == name) {
            None => added.push(Move::AddPart {
                part: name.clone(),
                fields: fields.clone(),
            }),
            Some((_, old)) => changed.extend(field_moves(name, old, fields)),
        }
    }
    let removed = before
        .iter()
        .filter(|(name, _)| !after.iter().any(|(n, _)| n == name))
        .map(|(name, fields)| Move::RemovePart {
            part: name.clone(),
            fields: fields.clone(),
        });

    let old: Vec<(&Node, Node)> = links(from).iter().map(|l| (l, canonical(l))).collect();
    let new: Vec<(&Node, Node)> = links(to).iter().map(|l| (l, canonical(l))).collect();
    let mut kept = vec![false; new.len()];
    let mut gone = Vec::new();
    for (link, form) in &old {
        match (0..new.len()).find(|&j| !kept[j] && new[j].1 == *form) {
            Some(j) => kept[j] = true,
            None => gone.push(*link),
        }
    }
    let fresh: Vec<&Node> = new
        .iter()
        .zip(&kept)
        .filter(|(_, kept)| !**kept)
        .map(|((link, _), _)| *link)
        .collect();
    let mut paired = vec![false; fresh.len()];
    let mut relinks = Vec::new();
    let mut unlinks = Vec::new();
    for link in gone {
        let pair = link.get("to").and((0..fresh.len()).find(|&j| {
            !paired[j]
                && fresh[j].get("to").is_some()
                && without_target(fresh[j]) == without_target(link)
        }));
        match pair {
            Some(j) => {
                paired[j] = true;
                relinks.push(Move::RelinkLink {
                    link: link.clone(),
                    to: fresh[j].get("to").cloned().unwrap_or(Node::Null),
                });
            }
            None => unlinks.push(Move::RemoveLink { link: link.clone() }),
        }
    }
    let links_added = fresh
        .iter()
        .zip(&paired)
        .filter(|(_, paired)| !**paired)
        .map(|(link, _)| Move::AddLink {
            link: (*link).clone(),
        });

    let mut left = border(from);
    let mut put = Vec::new();
    for entry in border(to) {
        match left.iter().position(|e| *e == entry) {
            Some(i) => {
                left.remove(i);
            }
            None => put.push(Move::PutOnBorder { part: entry }),
        }
    }
    let taken = left.into_iter().map(|part| Move::TakeOffBorder { part });

    let mut moves = added;
    moves.extend(changed);
    moves.extend(links_added);
    moves.extend(relinks);
    moves.extend(unlinks);
    moves.extend(put);
    moves.extend(taken);
    moves.extend(removed);
    Ok(moves)
}

/// Sets `key` of a map, in its place when the map has it, else at the end.
fn set_key(map: &mut Node, key: &str, value: Node) {
    if let Node::Map(entries) = map {
        match entries.iter_mut().find(|(k, _)| k == key) {
            Some((_, v)) => *v = value,
            None => entries.push((key.to_string(), value)),
        }
    }
}

/// The value of `key` of the document, made `empty` first when it is not written or null.
fn section<'a>(doc: &'a mut Node, key: &str, empty: Node) -> Result<&'a mut Node, String> {
    let Node::Map(entries) = doc else {
        return Err("the document is not a map".to_string());
    };
    let at = match entries.iter().position(|(k, _)| k == key) {
        Some(at) => at,
        None => {
            entries.push((key.to_string(), Node::Null));
            entries.len() - 1
        }
    };
    let value = &mut entries[at].1;
    if *value == Node::Null {
        *value = empty;
    }
    Ok(value)
}

fn part_fields<'a>(doc: &'a mut Node, part: &str) -> Result<&'a mut Node, String> {
    let Node::Map(parts) = section(doc, "parts", Node::Map(Vec::new()))? else {
        return Err("`parts` is not a map".to_string());
    };
    parts
        .iter_mut()
        .find(|(name, _)| name == part)
        .map(|(_, fields)| fields)
        .ok_or_else(|| format!("the design has no part `{part}`"))
}

fn seq<'a>(doc: &'a mut Node, key: &str) -> Result<&'a mut Vec<Node>, String> {
    match section(doc, key, Node::Seq(Vec::new()))? {
        Node::Seq(items) => Ok(items),
        _ => Err(format!("`{key}` is not a list")),
    }
}

fn find_link(links: &[Node], link: &Node) -> Result<usize, String> {
    let wanted = canonical(link);
    links
        .iter()
        .position(|l| canonical(l) == wanted)
        .ok_or_else(|| "the design has no such link".to_string())
}

fn apply_one(doc: &mut Node, step: &Move) -> Result<(), String> {
    match step {
        Move::AddPart { part, fields } => {
            let Node::Map(parts) = section(doc, "parts", Node::Map(Vec::new()))? else {
                return Err("`parts` is not a map".to_string());
            };
            if parts.iter().any(|(name, _)| name == part) {
                return Err(format!("the design has a part `{part}` already"));
            }
            parts.push((part.clone(), fields.clone()));
        }
        Move::RemovePart { part, fields } => {
            let Node::Map(parts) = section(doc, "parts", Node::Map(Vec::new()))? else {
                return Err("`parts` is not a map".to_string());
            };
            let at = parts
                .iter()
                .position(|(name, _)| name == part)
                .ok_or_else(|| format!("the design has no part `{part}`"))?;
            if canonical(&parts[at].1) != canonical(fields) {
                return Err(format!("the part `{part}` is not as the move removes it"));
            }
            parts.remove(at);
        }
        Move::RehomePart { part, from, to } => set_field(doc, part, "in", from, to)?,
        Move::ChangeHolder { part, from, to } => set_field(doc, part, "held_by", from, to)?,
        Move::SetField {
            part,
            field,
            from,
            to,
        } => set_field(doc, part, field, from, to)?,
        Move::AddLink { link } => seq(doc, "links")?.push(link.clone()),
        Move::RemoveLink { link } => {
            let links = seq(doc, "links")?;
            let at = find_link(links, link)?;
            links.remove(at);
        }
        Move::RelinkLink { link, to } => {
            let links = seq(doc, "links")?;
            let at = find_link(links, link)?;
            set_key(&mut links[at], "to", to.clone());
        }
        Move::PutOnBorder { part } => seq(doc, "border")?.push(Node::Str(part.clone())),
        Move::TakeOffBorder { part } => {
            let border = seq(doc, "border")?;
            let at = border
                .iter()
                .position(|entry| entry.text() == *part)
                .ok_or_else(|| format!("the border has no entry `{part}`"))?;
            border.remove(at);
        }
    }
    Ok(())
}

fn set_field(
    doc: &mut Node,
    part: &str,
    key: &str,
    from: &Option<Node>,
    to: &Option<Node>,
) -> Result<(), String> {
    let Node::Map(fields) = part_fields(doc, part)? else {
        return Err(format!("the part `{part}` is not a map"));
    };
    let at = fields.iter().position(|(k, _)| k == key);
    let now = at.map(|i| fields[i].1.clone());
    if now.as_ref().map(canonical) != from.as_ref().map(canonical) {
        return Err(format!(
            "`{key}` of `{part}` is {}, and the move changes it from {}",
            shown(&now),
            shown(from)
        ));
    }
    match (at, to) {
        (Some(i), Some(value)) => fields[i].1 = value.clone(),
        (Some(i), None) => {
            fields.remove(i);
        }
        (None, Some(value)) => fields.push((key.to_string(), value.clone())),
        (None, None) => {}
    }
    Ok(())
}

/// Applies the moves one after another. Fails, naming the move, when a move does not fit the
/// design: it adds a part the design has, or removes or changes what the design does not hold
/// as the move expects.
pub fn apply(doc: &Node, moves: &[Move]) -> Result<Node, String> {
    let mut doc = doc.clone();
    for step in moves {
        apply_one(&mut doc, step).map_err(|e| format!("{}: {e}", step.text()))?;
    }
    Ok(doc)
}

/// The steps of a change, each the indexes of its moves, in the order the search tries them.
///
/// A step is one move, or the moves that pass only together: a part that is added, with every
/// move that writes its name (a link to it, a part placed in it, a field that names it), and a
/// part that is removed, with every move that takes its name out. Apart they would leave a part
/// that nothing names (`unreachable_parts`) or a name that is no part (`unknown_link_parts`,
/// `part_outside_organization`). The grouping is closed: a move in a group that names another
/// added part brings that part's group along.
pub fn steps(moves: &[Move]) -> Vec<Vec<usize>> {
    let mut root: Vec<usize> = (0..moves.len()).collect();
    fn find(root: &mut [usize], i: usize) -> usize {
        let mut at = i;
        while root[at] != at {
            root[at] = root[root[at]];
            at = root[at];
        }
        at
    }
    let mut added = BTreeMap::new();
    let mut removed = BTreeMap::new();
    for (i, step) in moves.iter().enumerate() {
        match step {
            Move::AddPart { part, .. } => {
                added.insert(part.as_str(), i);
            }
            Move::RemovePart { part, .. } => {
                removed.insert(part.as_str(), i);
            }
            _ => {}
        }
    }
    for (i, step) in moves.iter().enumerate() {
        let (written, taken) = step.names();
        let ties = written
            .iter()
            .filter_map(|name| added.get(name.as_str()))
            .chain(taken.iter().filter_map(|name| removed.get(name.as_str())));
        for &j in ties {
            let (a, b) = (find(&mut root, i), find(&mut root, j));
            root[a] = b;
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..moves.len() {
        let at = find(&mut root, i);
        groups.entry(at).or_default().push(i);
    }
    let rank = |group: &[usize]| {
        let has = |op: &str| group.iter().any(|&i| moves[i].operation() == op);
        if has("add_part") {
            0
        } else if has("remove_part") {
            9
        } else {
            group.iter().map(|&i| moves[i].rank()).min().unwrap_or(0)
        }
    };
    let mut steps: Vec<Vec<usize>> = groups.into_values().collect();
    steps.sort_by_key(|group| (rank(group), group[0]));
    steps
}

/// The end of a change whose design breaks a rule by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum End {
    First,
    Last,
}

/// What a search found.
#[derive(Debug)]
pub enum Plan {
    /// An order: the steps, each the indexes of its moves, such that every design after a step
    /// passes the check but for accepted violations. `kept`: the accepted violations the last
    /// design still breaks.
    Ordered {
        steps: Vec<Vec<usize>>,
        checks: usize,
        kept: Vec<Violation>,
    },
    /// The first or the last design breaks a rule itself beyond the accepted violations, so no
    /// order passes. `violations` are those beyond the accepted ones.
    Broken {
        end: End,
        violations: Vec<Violation>,
        checks: usize,
    },
    /// No order found. After the steps `applied`, which pass, every next step breaks a rule:
    /// each step of `refusals` with the first rule it breaks. `steps` is the number of steps.
    /// With `bound_reached` the search stopped at its bound first, and `applied` and
    /// `refusals` are the deepest dead end it had seen.
    Blocked {
        applied: Vec<Vec<usize>>,
        refusals: Vec<(Vec<usize>, Violation)>,
        steps: usize,
        checks: usize,
        bound_reached: bool,
    },
}

impl Plan {
    /// 0 for an order, 1 for none.
    pub fn exit_code(&self) -> u8 {
        u8::from(!matches!(self, Plan::Ordered { .. }))
    }
}

/// Accepted violations, each as its rule and its subject. A violation is accepted when one
/// entry names its rule and its subject; its message does not count.
pub type Accepted = BTreeSet<(String, String)>;

fn key(violation: &Violation) -> (String, String) {
    (violation.rule.clone(), violation.subject.clone())
}

/// Reads a file of accepted violations for the design of `organization`: the JSON
/// `orgspec check --json` prints, one array of objects, or one such object. Every object whose
/// `organization` is `organization` adds the `rule` and `subject` of each entry of its
/// `violations`; other keys are not read. Fails when the text is no such JSON or no object
/// names the organization.
pub fn accepted(text: &str, organization: &str) -> Result<Accepted, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|e| format!("not the JSON of orgspec check: {e}"))?;
    let objects = match &value {
        Value::Array(items) => items.iter().collect(),
        Value::Object(_) => vec![&value],
        _ => return Err("not the JSON of orgspec check: no array or object".to_string()),
    };
    let mut out = Accepted::new();
    let mut named = false;
    for object in objects {
        if object.get("organization").and_then(Value::as_str) != Some(organization) {
            continue;
        }
        named = true;
        let Some(violations) = object.get("violations").and_then(Value::as_array) else {
            return Err(format!(
                "the entry of `{organization}` has no list `violations`"
            ));
        };
        for v in violations {
            let field = |name: &str| {
                v.get(name)
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| {
                        format!("a violation of `{organization}` has no text `{name}`: {v}")
                    })
            };
            out.insert((field("rule")?, field("subject")?));
        }
    }
    if named {
        Ok(out)
    } else {
        Err(format!(
            "no entry names the organization `{organization}` of the design"
        ))
    }
}

type DeadEnd = (Vec<usize>, Vec<(usize, Violation)>);

struct Search<'a, F> {
    moves: &'a [Move],
    steps: &'a [Vec<usize>],
    valid: F,
    bound: usize,
    checks: usize,
    seen: HashSet<(Vec<bool>, Accepted)>,
    path: Vec<usize>,
    deepest: Option<DeadEnd>,
    bound_reached: bool,
}

impl<F: FnMut(&Node) -> Vec<Violation>> Search<'_, F> {
    /// Depth first from the design `doc` with the steps `taken` applied, which breaks the
    /// accepted violations `allowed` and no other. True when every step is taken; `path` is
    /// then the order. A next design may break only what `allowed` holds, and an accepted
    /// violation it no longer breaks leaves `allowed` for the steps after it.
    fn run(&mut self, doc: &Node, taken: &mut Vec<bool>, allowed: &Accepted) -> bool {
        if taken.iter().all(|t| *t) {
            return true;
        }
        if !self.seen.insert((taken.clone(), allowed.clone())) {
            return false;
        }
        let mut refusals = Vec::new();
        let mut passed = false;
        for s in 0..self.steps.len() {
            if taken[s] {
                continue;
            }
            if self.checks >= self.bound {
                self.bound_reached = true;
                break;
            }
            self.checks += 1;
            let picked: Vec<Move> = self.steps[s]
                .iter()
                .map(|&i| self.moves[i].clone())
                .collect();
            let first = match apply(doc, &picked) {
                Err(message) => Some(Violation {
                    rule: "move_does_not_apply".to_string(),
                    gate: true,
                    subject: picked[0].text(),
                    message,
                }),
                Ok(next) => {
                    let found = (self.valid)(&next);
                    match found.iter().find(|v| !allowed.contains(&key(v))) {
                        Some(violation) => Some(violation.clone()),
                        None => {
                            let left: Accepted = found.iter().map(key).collect();
                            passed = true;
                            taken[s] = true;
                            self.path.push(s);
                            if self.run(&next, taken, &left) {
                                return true;
                            }
                            taken[s] = false;
                            self.path.pop();
                            None
                        }
                    }
                }
            };
            if let Some(violation) = first {
                refusals.push((s, violation));
            }
            if self.bound_reached {
                break;
            }
        }
        let deeper = self
            .deepest
            .as_ref()
            .is_none_or(|(path, _)| self.path.len() > path.len());
        if (!passed || self.bound_reached) && deeper {
            self.deepest = Some((self.path.clone(), refusals));
        }
        false
    }
}

/// Searches an order of the steps of `moves` from `from` to `to` in which every design passes
/// `valid`, which returns the gated violations of a design (none: it passes). The first and
/// the last design are checked first. At most `bound` designs are checked in all.
pub fn plan(
    from: &Node,
    to: &Node,
    moves: &[Move],
    bound: usize,
    valid: impl FnMut(&Node) -> Vec<Violation>,
) -> Plan {
    plan_accepting(from, to, moves, bound, &Accepted::new(), valid)
}

/// Searches an order as [`plan`] does, in which a design may break the `accepted` violations.
/// The first design may break any of them; the accepted ones it does not break are dropped.
/// Every later design, the last included, breaks no violation beyond those the design before
/// it broke and were accepted: an accepted violation that a step took away does not come back.
pub fn plan_accepting(
    from: &Node,
    to: &Node,
    moves: &[Move],
    bound: usize,
    accepted: &Accepted,
    mut valid: impl FnMut(&Node) -> Vec<Violation>,
) -> Plan {
    let steps = steps(moves);
    let mut checks = 0;
    let mut allowed = accepted.clone();
    let mut kept = Vec::new();
    for (end, doc) in [(End::First, from), (End::Last, to)] {
        if checks >= bound {
            return Plan::Blocked {
                applied: Vec::new(),
                refusals: Vec::new(),
                steps: steps.len(),
                checks,
                bound_reached: true,
            };
        }
        checks += 1;
        let found = valid(doc);
        let violations: Vec<Violation> = found
            .iter()
            .filter(|v| !allowed.contains(&key(v)))
            .cloned()
            .collect();
        if !violations.is_empty() {
            return Plan::Broken {
                end,
                violations,
                checks,
            };
        }
        if end == End::First {
            allowed = found.iter().map(key).collect();
        } else {
            kept = found;
        }
    }
    let mut search = Search {
        moves,
        steps: &steps,
        valid,
        bound,
        checks,
        seen: HashSet::new(),
        path: Vec::new(),
        deepest: None,
        bound_reached: false,
    };
    let mut taken = vec![false; steps.len()];
    if search.run(from, &mut taken, &allowed) {
        return Plan::Ordered {
            steps: search.path.iter().map(|&s| steps[s].clone()).collect(),
            checks: search.checks,
            kept,
        };
    }
    let (path, refusals) = search.deepest.take().unwrap_or_default();
    Plan::Blocked {
        applied: path.iter().map(|&s| steps[s].clone()).collect(),
        refusals: refusals
            .into_iter()
            .map(|(s, violation)| (steps[s].clone(), violation))
            .collect(),
        steps: steps.len(),
        checks: search.checks,
        bound_reached: search.bound_reached,
    }
}

fn numbers(step: &[usize]) -> Vec<usize> {
    step.iter().map(|i| i + 1).collect()
}

fn step_lines(moves: &[Move], steps: &[Vec<usize>], lines: &mut Vec<String>) {
    for (k, step) in steps.iter().enumerate() {
        for &i in step {
            lines.push(format!(
                "step {} move {}: {}",
                k + 1,
                i + 1,
                moves[i].text()
            ));
        }
    }
}

/// What `orgspec change` prints: the moves step by step, or the rules that block, then one
/// summary line that starts with `head`. `accepted` is the number of accepted violations
/// `--accept` read, none without it.
pub fn lines(plan: &Plan, moves: &[Move], head: &str, accepted: Option<usize>) -> Vec<String> {
    let mut lines = Vec::new();
    let count = moves.len();
    let beyond = if accepted.is_some() {
        " beyond the accepted ones"
    } else {
        ""
    };
    match plan {
        Plan::Ordered {
            steps,
            checks,
            kept,
        } => {
            step_lines(moves, steps, &mut lines);
            for v in kept {
                lines.push(format!("kept: {} {} {}", v.rule, v.subject, v.message));
            }
            let passes = match accepted {
                None => "every step passes orgspec check".to_string(),
                Some(n) => format!(
                    "no step adds a violation beyond the {n} accepted, the last design keeps {} of them",
                    kept.len()
                ),
            };
            lines.push(format!(
                "{head}, {count} move(s) in {} step(s), {passes}, {checks} check(s) of at most {MAX_CHECKS}",
                steps.len()
            ));
        }
        Plan::Broken {
            end,
            violations,
            checks,
        } => {
            let which = match end {
                End::First => "first",
                End::Last => "last",
            };
            for v in violations {
                lines.push(format!(
                    "blocked: {} {} {}; the {which} design breaks it itself",
                    v.rule, v.subject, v.message
                ));
            }
            lines.push(format!(
                "{head}, {count} move(s); no order: the {which} design breaks {} rule(s){beyond}, {checks} check(s)",
                violations.len()
            ));
        }
        Plan::Blocked {
            applied,
            refusals,
            steps,
            checks,
            bound_reached,
        } => {
            step_lines(moves, applied, &mut lines);
            for (step, v) in refusals {
                let by: Vec<String> = step
                    .iter()
                    .map(|&i| format!("move {}: {}", i + 1, moves[i].text()))
                    .collect();
                lines.push(format!(
                    "blocked: {} {} {}; by {}",
                    v.rule,
                    v.subject,
                    v.message,
                    by.join("; ")
                ));
            }
            let found = if *bound_reached {
                format!("no order found within the bound of {MAX_CHECKS} checks; deepest dead end")
            } else {
                "no order".to_string()
            };
            lines.push(format!(
                "{head}, {count} move(s); {found}: after {} of {steps} step(s) every next step breaks a rule{beyond}, {checks} check(s)",
                applied.len()
            ));
        }
    }
    lines
}

/// What `orgspec change --json` prints. `accepted` is as for [`lines`]; the object gives it as
/// `accepted`, null without `--accept`.
pub fn report(
    plan: &Plan,
    moves: &[Move],
    from: &str,
    to: &str,
    types: &[String],
    accepted: Option<usize>,
) -> Value {
    let listed: Vec<Value> = moves
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let mut value = step.json();
            value["number"] = Value::from(i + 1);
            value
        })
        .collect();
    let violation =
        |v: &Violation| json!({ "rule": v.rule, "subject": v.subject, "message": v.message });
    let mut out = json!({
        "from": from,
        "to": to,
        "types": types,
        "ordered": matches!(plan, Plan::Ordered { .. }),
        "moves": listed,
        "bound": MAX_CHECKS,
        "accepted": accepted,
    });
    match plan {
        Plan::Ordered {
            steps,
            checks,
            kept,
        } => {
            let steps: Vec<Vec<usize>> = steps.iter().map(|s| numbers(s)).collect();
            let kept: Vec<Value> = kept.iter().map(violation).collect();
            out["steps"] = json!(steps);
            out["kept"] = json!(kept);
            out["checks"] = json!(checks);
            out["bound_reached"] = json!(false);
        }
        Plan::Broken {
            end,
            violations,
            checks,
        } => {
            let blocked: Vec<Value> = violations.iter().map(violation).collect();
            out["broken"] = json!(if *end == End::First { "first" } else { "last" });
            out["blocked"] = json!(blocked);
            out["checks"] = json!(checks);
            out["bound_reached"] = json!(false);
        }
        Plan::Blocked {
            applied,
            refusals,
            checks,
            bound_reached,
            ..
        } => {
            let applied: Vec<Vec<usize>> = applied.iter().map(|s| numbers(s)).collect();
            let blocked: Vec<Value> = refusals
                .iter()
                .map(|(step, v)| {
                    let mut value = violation(v);
                    value["moves"] = json!(numbers(step));
                    value
                })
                .collect();
            out["applied"] = json!(applied);
            out["blocked"] = json!(blocked);
            out["checks"] = json!(checks);
            out["bound_reached"] = json!(bound_reached);
        }
    }
    out
}
