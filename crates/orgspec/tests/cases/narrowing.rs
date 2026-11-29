//! A type narrows: an example design breaks no rule of a type its types extend, down to `base`,
//! once what its own types say for it is written out (the links its defaults added and the
//! dimensions its kinds fix), except the rules of the vocabulary: a kind or an attribute that
//! only its own types declare is unknown there.

use orgspec::check::check_design;
use orgspec::node::Node;
use orgspec::typeset::{TypePath, TypeSet};
use serde_yaml_ng::{Mapping, Value};
use std::path::{Path, PathBuf};

/// The rules that refuse a word a type extended does not know: a kind, an attribute, a link.
const VOCABULARY: &[&str] = &[
    "unknown_carries",
    "unknown_kind",
    "unknown_attribute",
    "missing_attribute",
    "kind_block_mismatch",
    "kind_dimension_mismatch",
];

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn examples() -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(repository().join("organizations"))
        .expect("organizations/")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "yaml"))
        .collect();
    files.sort();
    files
}

/// The link a default added, from its name `from->to:carries`.
fn link(name: &str) -> Value {
    let (ends, carries) = name.rsplit_once(':').expect("from->to:carries");
    let (from, to) = ends.split_once("->").expect("from->to");
    let mut link = Mapping::new();
    for (key, value) in [("from", from), ("to", to), ("carries", carries)] {
        link.insert(Value::from(key), Value::from(value));
    }
    Value::Mapping(link)
}

fn scalar(node: &Node) -> Value {
    match node {
        Node::Bool(b) => Value::from(*b),
        Node::Int(i) => Value::from(*i),
        Node::Float(f) => Value::from(*f),
        other => Value::from(other.text()),
    }
}

/// The design of `file` as the type `of`, with `added` written into its links and the
/// dimensions each part's kind fixes under `set` written into the part.
fn rewritten(file: &Path, of: &str, added: &[String], set: &TypeSet, into: &Path) {
    let text = std::fs::read_to_string(file).expect("the design");
    let mut doc: Value = serde_yaml_ng::from_str(&text).expect("YAML");
    doc["type"] = Value::from(of);
    let links = doc["links"].as_sequence_mut().expect("links");
    links.extend(added.iter().map(|name| link(name)));
    let parts = doc["parts"].as_mapping_mut().expect("parts");
    for (_, part) in parts.iter_mut() {
        let Some(kind) = part.get("kind").and_then(Value::as_str).map(str::to_string) else {
            continue;
        };
        let part = part.as_mapping_mut().expect("a part");
        for k in set.kind_chain(&kind) {
            for (field, value) in &k.fixed {
                let key = Value::from(field.as_str());
                if !part.contains_key(&key) {
                    part.insert(key, scalar(value));
                }
            }
        }
    }
    std::fs::write(into, serde_yaml_ng::to_string(&doc).expect("YAML")).expect("written");
}

#[test]
fn an_example_design_breaks_no_rule_of_a_type_it_extends_but_its_words() {
    let types = vec![repository().join("types")];
    let path = TypePath::scan(&types).expect("types/");
    let scratch = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("narrowing");
    std::fs::create_dir_all(&scratch).expect("scratch");
    let files = examples();
    assert!(files.len() >= 8, "{files:?}");
    let mut checked = 0;
    for file in files {
        let report = check_design(&file, &types).expect("the example");
        assert!(report.valid, "{}: {:#?}", file.display(), report.violations);
        let set = path
            .resolve(&report.declared, "the test")
            .expect("types")
            .set;
        let added: Vec<String> = report.defaults.values().flatten().cloned().collect();
        for of in report.types.iter().filter(|t| !report.declared.contains(t)) {
            let copy = scratch.join(format!("{}-as-{of}.yaml", report.organization));
            rewritten(&file, of, &added, &set, &copy);
            let under = check_design(&copy, &types).expect("the copy");
            let broken: Vec<(&str, &str)> = under
                .violations
                .iter()
                .filter(|v| v.gate && !VOCABULARY.contains(&v.rule.as_str()))
                .map(|v| (v.rule.as_str(), v.subject.as_str()))
                .collect();
            assert!(broken.is_empty(), "{} as {of}: {broken:?}", file.display());
            checked += 1;
        }
    }
    assert!(
        checked >= 7,
        "{checked} designs checked under a type they extend"
    );
}
