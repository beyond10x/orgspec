//! An assignments document (`orgspec-assignments/1`): who holds which position of a design.
//!
//! A design names no party. Who holds a seat is this separate document, kept where fewer people
//! read it than read the design. A holder is a handle the organization chooses; the checker
//! compares handles and reads nothing else about them.

use crate::node::{self, Node};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

pub const FORMAT: &str = "orgspec-assignments/1";

const KEYS: &[&str] = &["format", "organization", "origin", "summary", "assignments"];
const ENTRY_KEYS: &[&str] = &["position", "holder", "scope"];

/// One holder in one position, optionally for one outside relationship (`scope`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assignment {
    pub position: String,
    pub holder: String,
    /// The relationship part the assignment is limited to; none means the whole position.
    pub scope: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Assignments {
    pub file: PathBuf,
    /// The organization of the design the assignments are for.
    pub organization: String,
    pub entries: Vec<Assignment>,
}

fn text(node: &Node, key: &str, at: &str) -> Result<String, String> {
    node.get(key)
        .ok_or_else(|| format!("{at}: missing key `{key}`"))?
        .scalar_text()
        .ok_or_else(|| format!("{at}.{key}: expected a name"))
}

impl Assignments {
    /// Reads an assignments document. Fails when it does not have the shape of the format.
    pub fn read(doc: &Node, file: &Path) -> Result<Assignments, String> {
        if !matches!(doc, Node::Map(_)) {
            return Err("the document is not a map".to_string());
        }
        match doc.get("format").map(Node::text) {
            None => return Err("missing key `format`".to_string()),
            Some(found) if found != FORMAT => {
                return Err(format!("unknown format `{found}`, expected `{FORMAT}`"));
            }
            Some(_) => {}
        }
        if let Some(path) = doc.repeated_keys().first() {
            return Err(format!("{}: the key is written twice", path.join(".")));
        }
        if let Some((key, _)) = doc
            .entries()
            .iter()
            .find(|(key, _)| !KEYS.contains(&key.as_str()))
        {
            return Err(format!("an assignments document has no key `{key}`"));
        }
        let organization = text(doc, "organization", "the document")?;
        let mut entries = Vec::new();
        match doc.get("assignments") {
            None | Some(Node::Null) => {}
            Some(Node::Seq(items)) => {
                for (i, item) in items.iter().enumerate() {
                    let at = format!("assignments[{i}]");
                    if !matches!(item, Node::Map(_)) {
                        return Err(format!("{at}: expected a map"));
                    }
                    if let Some((key, _)) = item
                        .entries()
                        .iter()
                        .find(|(key, _)| !ENTRY_KEYS.contains(&key.as_str()))
                    {
                        return Err(format!("{at}: an assignment has no key `{key}`"));
                    }
                    entries.push(Assignment {
                        position: text(item, "position", &at)?,
                        holder: text(item, "holder", &at)?,
                        scope: match item.get("scope") {
                            None => None,
                            Some(_) => Some(text(item, "scope", &at)?),
                        },
                    });
                }
            }
            Some(_) => return Err("assignments: expected a list".to_string()),
        }
        Ok(Assignments {
            file: file.to_path_buf(),
            organization,
            entries,
        })
    }

    /// Reads the document in `file`.
    pub fn load(file: &Path) -> Result<Assignments, String> {
        let doc = node::load(file)?;
        Assignments::read(&doc, file).map_err(|e| format!("{}: {e}", file.display()))
    }

    /// The holders of each position, each once.
    pub fn holders(&self) -> BTreeMap<&str, BTreeSet<&str>> {
        let mut held: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for entry in &self.entries {
            held.entry(&entry.position)
                .or_default()
                .insert(&entry.holder);
        }
        held
    }
}
