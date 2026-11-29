//! `org.change`: the moves between two revisions of a design, applied to the first, and
//! `orgspec change`, which orders them so that every design between two steps passes
//! `orgspec check`.

use super::common::fixtures;
use orgspec::change::{self, Move, Plan};
use orgspec::check::check_design_doc;
use orgspec::node::{self, Node};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repository() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &Path) -> Node {
    node::load(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn fixture(path: &str) -> Node {
    read(&fixtures().join(path))
}

fn operations(moves: &[Move]) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = moves.iter().map(Move::operation).collect();
    names.sort_unstable();
    names
}

/// The moves from `a` to `b` turn `a` into `b`, the moves back turn `b` into `a`, and a design
/// has no move to itself.
fn round_trip(a: &Node, b: &Node, label: &str) -> Vec<Move> {
    let moves = change::diff(a, b).unwrap_or_else(|e| panic!("{label}: {e}"));
    let applied = change::apply(a, &moves).unwrap_or_else(|e| panic!("{label}: {e}"));
    assert!(
        change::same(&applied, b),
        "{label}: apply(diff(a, b), a) is not b"
    );
    let back = change::diff(b, a).unwrap_or_else(|e| panic!("{label}: {e}"));
    let returned = change::apply(b, &back).unwrap_or_else(|e| panic!("{label}: {e}"));
    assert!(
        change::same(&returned, a),
        "{label}: apply(diff(b, a), b) is not a"
    );
    assert!(change::diff(a, a).expect("a design").is_empty(), "{label}");
    assert!(!change::same(a, b) || moves.is_empty(), "{label}");
    moves
}

#[test]
fn the_moves_of_a_pair_are_typed_and_turn_the_first_design_into_the_second() {
    let moves = round_trip(
        &fixture("change/ordered/from.yaml"),
        &fixture("change/ordered/to.yaml"),
        "ordered",
    );
    assert_eq!(
        operations(&moves),
        [
            "add_link",
            "add_link",
            "add_link",
            "add_link",
            "add_part",
            "add_part",
            "add_part",
            "add_part",
            "change_holder",
            "put_on_border",
            "rehome_part",
            "relink_link",
            "remove_link",
            "remove_link",
            "remove_part",
            "set_field",
            "set_field",
            "take_off_border",
        ]
    );
    let lines: Vec<String> = moves.iter().map(Move::text).collect();
    for line in [
        "rehome_part lead: in counter -> owners",
        "change_holder barista: held_by (none) -> mixed",
        "set_field barista: seats 2 -> 3",
        "set_field barista: agent_share (none) -> 0.5",
        "relink_link barista->coffee:responsible to tea",
        "remove_link barista->lead:escalates {after: 1h}",
        "remove_part stock {block: decision_class}",
        "add_part roaster {block: position, in: roastery, role: roaster_role}",
        "add_link barista->lead:answers_to",
        "put_on_border lead",
        "take_off_border barista",
    ] {
        assert!(lines.iter().any(|l| l == line), "{line} not in {lines:#?}");
    }
}

#[test]
fn a_moved_accountability_is_a_removal_and_an_addition() {
    let moves = round_trip(
        &fixture("change/blocked/from.yaml"),
        &fixture("change/blocked/to.yaml"),
        "blocked",
    );
    assert_eq!(operations(&moves), ["add_link", "remove_link"]);
}

/// An edited copy of a design: one move of every operation the design allows.
fn edited(a: &Node) -> Node {
    let Node::Map(mut doc) = a.clone() else {
        panic!("a map")
    };
    let entry = |doc: &mut Vec<(String, Node)>, key: &str| -> usize {
        doc.iter().position(|(k, _)| k == key).expect(key)
    };
    let parts = entry(&mut doc, "parts");
    let Node::Map(parts) = &mut doc[parts].1 else {
        panic!("parts")
    };
    let block = |fields: &Node| {
        fields
            .get("block")
            .and_then(Node::as_str)
            .map(str::to_string)
    };
    let organization = parts
        .iter()
        .find(|(_, f)| block(f).as_deref() == Some("organization"))
        .map(|(n, _)| n.clone())
        .expect("an organization part");
    let units: Vec<String> = parts
        .iter()
        .filter(|(_, f)| block(f).as_deref() == Some("unit"))
        .map(|(n, _)| n.clone())
        .collect();
    let position = parts
        .iter()
        .position(|(_, f)| block(f).as_deref() == Some("position"))
        .expect("a position part");
    let position_name = parts[position].0.clone();
    let Node::Map(fields) = &mut parts[position].1 else {
        panic!("fields")
    };
    let set = |fields: &mut Vec<(String, Node)>, key: &str, value: Node| match fields
        .iter_mut()
        .find(|(k, _)| k == key)
    {
        Some((_, v)) => *v = value,
        None => fields.push((key.to_string(), value)),
    };
    let held = fields
        .iter()
        .find(|(k, _)| k == "held_by")
        .and_then(|(_, v)| v.as_str());
    let holder = if held == Some("agent") {
        "human"
    } else {
        "agent"
    };
    set(fields, "held_by", Node::Str(holder.into()));
    set(fields, "seats", Node::Int(9));
    let home = fields
        .iter()
        .find(|(k, _)| k == "in")
        .map(|(_, v)| v.text());
    if let Some(other) = units.iter().find(|u| Some(*u) != home.as_ref()) {
        set(fields, "in", Node::Str(other.clone()));
    }
    let last = parts
        .iter()
        .rposition(|(_, f)| block(f).as_deref() != Some("organization"))
        .expect("a part");
    parts.remove(last);
    parts.push((
        "added_role".into(),
        node::parse("{ block: role, purpose: \"Added by an edit.\" }").expect("YAML"),
    ));
    let links = entry(&mut doc, "links");
    let Node::Seq(links) = &mut doc[links].1 else {
        panic!("links")
    };
    links.remove(0);
    let Node::Map(second) = &mut links[0] else {
        panic!("a link")
    };
    let to = second.iter_mut().find(|(k, _)| k == "to").expect("to");
    to.1 = Node::Str(if to.1.text() == organization {
        "added_role".into()
    } else {
        organization.clone()
    });
    links.push(
        node::parse(&format!(
            "{{ from: {position_name}, to: added_role, carries: informed }}"
        ))
        .expect("YAML"),
    );
    let border = match doc.iter().position(|(k, _)| k == "border") {
        Some(at) => at,
        None => {
            doc.push(("border".into(), Node::Seq(Vec::new())));
            doc.len() - 1
        }
    };
    let Node::Seq(border) = &mut doc[border].1 else {
        panic!("border")
    };
    if !border.is_empty() {
        border.remove(0);
    }
    border.push(Node::Str(organization));
    Node::Map(doc)
}

#[test]
fn every_example_design_and_an_edited_copy_of_it_round_trip() {
    let mut files: Vec<PathBuf> = std::fs::read_dir(repository().join("organizations"))
        .expect("organizations/")
        .map(|e| e.expect("an entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "yaml"))
        .collect();
    files.sort();
    assert_eq!(files.len(), 8, "{files:?}");
    for file in &files {
        let a = read(file);
        let b = edited(&a);
        let label = file.display().to_string();
        let moves = round_trip(&a, &b, &label);
        let found = operations(&moves);
        for operation in [
            "add_part",
            "remove_part",
            "change_holder",
            "set_field",
            "add_link",
            "remove_link",
            "relink_link",
            "put_on_border",
        ] {
            assert!(
                found.contains(&operation),
                "{label}: no {operation} in {found:?}"
            );
        }
    }
    let notes = read(&repository().join("organizations/notes-company.yaml"));
    let reorganized = fixture("change/examples/notes-company-reorganized.yaml");
    round_trip(&notes, &reorganized, "notes-company");
}

#[test]
fn a_move_that_does_not_fit_the_design_is_refused() {
    let from = fixture("change/ordered/from.yaml");
    let to = fixture("change/ordered/to.yaml");
    let moves = change::diff(&from, &to).expect("moves");
    let error = change::apply(&to, &moves).expect_err("the moves are made for `from`");
    assert!(!error.is_empty());
}

#[test]
fn two_organizations_are_no_change() {
    let error = change::diff(
        &fixture("change/ordered/from.yaml"),
        &fixture("change/refused/other-organization.yaml"),
    )
    .expect_err("two organizations");
    assert!(error.contains("organization"), "{error}");
}

fn orgspec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orgspec"))
        .current_dir(fixtures())
        .env_remove("ORGSPEC_TYPE_PATH")
        .args(args)
        .output()
        .expect("orgspec runs")
}

fn json(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|e| {
        panic!(
            "{e}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// The steps of a JSON report, each as the move numbers it takes.
fn steps(report: &Value) -> Vec<Vec<usize>> {
    report["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .map(|step| {
            step.as_array()
                .expect("a step")
                .iter()
                .map(|n| n.as_u64().expect("a number") as usize)
                .collect()
        })
        .collect()
}

/// Applies the steps one after another and checks every design on the way with the check
/// `orgspec check` runs.
fn every_step_passes(from: &Node, moves: &[Move], steps: &[Vec<usize>], dirs: &[PathBuf]) {
    let mut at = from.clone();
    let mut taken = 0;
    for (i, step) in steps.iter().enumerate() {
        let picked: Vec<Move> = step.iter().map(|n| moves[n - 1].clone()).collect();
        taken += picked.len();
        at = change::apply(&at, &picked).unwrap_or_else(|e| panic!("step {}: {e}", i + 1));
        let report = check_design_doc(&format!("step {}", i + 1), &at, dirs, None)
            .unwrap_or_else(|e| panic!("step {}: {e}", i + 1));
        assert!(report.valid, "step {}: {:#?}", i + 1, report.violations);
    }
    assert_eq!(taken, moves.len(), "every move is taken once");
}

#[test]
fn change_prints_an_order_in_which_every_step_passes_the_check() {
    let out = orgspec(&[
        "change",
        "--json",
        "change/ordered/from.yaml",
        "change/ordered/to.yaml",
    ]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report = json(&out);
    assert_eq!(report["ordered"], Value::Bool(true));
    let from = fixture("change/ordered/from.yaml");
    let to = fixture("change/ordered/to.yaml");
    let moves = change::diff(&from, &to).expect("moves");
    assert_eq!(report["moves"].as_array().map(Vec::len), Some(moves.len()));
    let steps = steps(&report);
    every_step_passes(&from, &moves, &steps, &[]);
    let at = |text: &str| {
        let n = moves.iter().position(|m| m.text() == text).expect(text) + 1;
        steps
            .iter()
            .position(|s| s.contains(&n))
            .expect("in a step")
    };
    assert!(
        at("add_link barista->lead:answers_to")
            < at("change_holder barista: held_by (none) -> mixed"),
        "an agent answers to a position before it holds the seat"
    );
    assert!(
        at("remove_link barista->lead:escalates {after: 1h}")
            < at("remove_part stock {block: decision_class}"),
        "the escalation ends before its target stops deciding"
    );
    assert_eq!(
        at("add_part roaster {block: position, in: roastery, role: roaster_role}"),
        at("add_link roaster->lead:reports_to"),
        "an added part lands with the links that name it"
    );
    assert_eq!(
        at("remove_part stock {block: decision_class}"),
        at("remove_link lead->stock:decides {mode: sole}"),
        "a removed part goes with the links that name it"
    );
    assert!(report["checks"].as_u64().expect("checks") <= change::MAX_CHECKS as u64);
    assert_eq!(report["bound"].as_u64(), Some(change::MAX_CHECKS as u64));

    let text = orgspec(&[
        "change",
        "change/ordered/from.yaml",
        "change/ordered/to.yaml",
    ]);
    assert_eq!(text.status.code(), Some(0));
    let lines: Vec<String> = String::from_utf8_lossy(&text.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(lines.len(), moves.len() + 1, "{lines:#?}");
    assert!(lines[0].starts_with("step 1 move "), "{lines:#?}");
    let last = lines.last().expect("a summary");
    assert!(
        last.starts_with(&format!(
            "orgspec change: change/ordered/from.yaml -> change/ordered/to.yaml: type base, {} move(s) in {} step(s), every step passes orgspec check, ",
            moves.len(),
            steps.len()
        )),
        "{last}"
    );
}

#[test]
fn change_names_the_rule_that_blocks_when_no_order_exists() {
    let out = orgspec(&[
        "change",
        "change/blocked/from.yaml",
        "change/blocked/to.yaml",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    assert!(
        lines.iter().any(
            |l| l.starts_with("blocked: subject_with_two_accountables coffee ")
                && l.ends_with("by move 1: add_link barista->coffee:accountable")
        ),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(
            |l| l.starts_with("blocked: subject_without_accountable coffee ")
                && l.ends_with("by move 2: remove_link lead->coffee:accountable")
        ),
        "{lines:#?}"
    );
    assert!(
        lines.last().is_some_and(
            |l| l.contains("no order: after 0 of 2 step(s) every next step breaks a rule")
        ),
        "{lines:#?}"
    );

    let out = orgspec(&[
        "change",
        "--json",
        "change/blocked/from.yaml",
        "change/blocked/to.yaml",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let report = json(&out);
    assert_eq!(report["ordered"], Value::Bool(false));
    let rules: Vec<&str> = report["blocked"]
        .as_array()
        .expect("blocked")
        .iter()
        .map(|b| b["rule"].as_str().expect("a rule"))
        .collect();
    assert_eq!(
        rules,
        [
            "subject_with_two_accountables",
            "subject_without_accountable"
        ]
    );
}

#[test]
fn change_holds_each_design_to_the_exceptions_of_its_day() {
    let run = |today: &str| {
        orgspec(&[
            "change",
            "--type-path",
            "exceptions/types",
            "--today",
            today,
            "change/excepted/from.yaml",
            "change/excepted/to.yaml",
        ])
    };
    let out = run("2026-06-30");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let out = run("2027-01-01");
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("blocked: agent_decides_only_reversible sorter->disposal:decides"),
        "{text}"
    );
}

#[test]
fn change_orders_the_largest_example_within_its_bound() {
    let from = repository().join("organizations/notes-company.yaml");
    let to = fixtures().join("change/examples/notes-company-reorganized.yaml");
    let out = orgspec(&[
        "change",
        "--json",
        from.to_str().expect("a path"),
        to.to_str().expect("a path"),
    ]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    let report = json(&out);
    let moves = change::diff(&read(&from), &read(&to)).expect("moves");
    every_step_passes(
        &read(&from),
        &moves,
        &steps(&report),
        &[repository().join("types")],
    );
}

#[test]
fn the_search_stops_at_its_bound() {
    let from = fixture("change/ordered/from.yaml");
    let to = fixture("change/ordered/to.yaml");
    let moves = change::diff(&from, &to).expect("moves");
    let mut checks = 0;
    let plan = change::plan(&from, &to, &moves, 3, |_| {
        checks += 1;
        Vec::new()
    });
    assert!(checks <= 3, "{checks}");
    match plan {
        Plan::Blocked { bound_reached, .. } => assert!(bound_reached),
        other => panic!("{other:?}"),
    }
}

/// Three fields change from 1 to 2. A design where `a` changed and exactly one of `b` and `c`
/// is refused, so the first order tried (`a` first) is a dead end and the search goes back.
#[test]
fn the_search_goes_back_from_a_dead_end() {
    let design = |a: u8, b: u8, c: u8| {
        node::parse(&format!(
            "format: orgspec-organization/1\norganization: o\nparts:\n  x: {{ block: role, a: {a}, b: {b}, c: {c} }}\n"
        ))
        .expect("YAML")
    };
    let (from, to) = (design(1, 1, 1), design(2, 2, 2));
    let moves = change::diff(&from, &to).expect("moves");
    let field = |doc: &Node, key: &str| {
        doc.get("parts")
            .and_then(|p| p.get("x"))
            .and_then(|x| x.get(key))
            .and_then(Node::as_i64)
    };
    let refused = |doc: &Node| {
        let two = |key| field(doc, key) == Some(2);
        two("a") && (two("b") != two("c"))
    };
    let plan = change::plan(&from, &to, &moves, 100, |doc| {
        if refused(doc) {
            vec![orgspec::check::Violation {
                rule: "invented".to_string(),
                gate: true,
                subject: "x".to_string(),
                message: String::new(),
            }]
        } else {
            Vec::new()
        }
    });
    let Plan::Ordered { steps, .. } = plan else {
        panic!("{plan:?}")
    };
    let order: Vec<String> = steps.iter().map(|s| moves[s[0]].text()).collect();
    assert_eq!(
        order,
        [
            "set_field x: b 1 -> 2",
            "set_field x: c 1 -> 2",
            "set_field x: a 1 -> 2"
        ]
    );
}

#[test]
fn change_refuses_two_organizations_with_exit_2() {
    let out = orgspec(&[
        "change",
        "change/ordered/from.yaml",
        "change/refused/other-organization.yaml",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("organization"));
}

fn text(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

/// Writes what `orgspec check --json <args>` prints into `name` under the test's scratch
/// directory and returns the path: the accepted violations as a user records them.
fn checked(name: &str, args: &[&str]) -> String {
    let mut all = vec!["check", "--json"];
    all.extend_from_slice(args);
    let out = orgspec(&all);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("change-accept");
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    let file = dir.join(name);
    std::fs::write(&file, &out.stdout).expect("written");
    file.to_str().expect("a path").to_string()
}

#[test]
fn change_orders_a_design_that_breaks_an_accepted_rule() {
    let pair = ["change/accepted/from.yaml", "change/accepted/to.yaml"];
    let out = orgspec(&["change", pair[0], pair[1]]);
    assert_eq!(out.status.code(), Some(1));
    let lines = text(&out);
    assert!(
        lines
            .last()
            .is_some_and(|l| l
                .ends_with("4 move(s); no order: the first design breaks 1 rule(s), 1 check(s)")),
        "{lines:#?}"
    );

    let recorded = checked("kiosk.json", &[pair[0]]);
    for accepted in [recorded.as_str(), "change/accepted/accepted.json"] {
        let out = orgspec(&["change", "--accept", accepted, pair[0], pair[1]]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{accepted}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let lines = text(&out);
        assert!(
            lines.contains(
                &"kept: subject_without_accountable tea no `accountable` link ends here"
                    .to_string()
            ),
            "{lines:#?}"
        );
        assert!(
            lines.last().is_some_and(|l| l.contains(
                "4 move(s) in 2 step(s), no step adds a violation beyond the 1 accepted, the last design keeps 1 of them, "
            )),
            "{lines:#?}"
        );

        let out = orgspec(&["change", "--json", "--accept", accepted, pair[0], pair[1]]);
        assert_eq!(out.status.code(), Some(0));
        let report = json(&out);
        assert_eq!(report["ordered"], Value::Bool(true));
        assert_eq!(report["accepted"].as_u64(), Some(1));
        let kept: Vec<(&str, &str)> = report["kept"]
            .as_array()
            .expect("kept")
            .iter()
            .map(|v| {
                (
                    v["rule"].as_str().expect("a rule"),
                    v["subject"].as_str().expect("a subject"),
                )
            })
            .collect();
        assert_eq!(kept, [("subject_without_accountable", "tea")]);
    }

    let out = orgspec(&["change", "--json", pair[0], pair[1]]);
    assert_eq!(json(&out)["accepted"], Value::Null);
}

#[test]
fn change_refuses_a_first_design_that_breaks_a_rule_beyond_the_accepted_ones() {
    let valid = checked("kiosk-valid.json", &["change/blocked/from.yaml"]);
    let out = orgspec(&[
        "change",
        "--accept",
        &valid,
        "change/accepted/from.yaml",
        "change/accepted/to.yaml",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let lines = text(&out);
    assert!(
        lines.iter().any(
            |l| l.starts_with("blocked: subject_without_accountable tea ")
                && l.ends_with("; the first design breaks it itself")
        ),
        "{lines:#?}"
    );
    assert!(
        lines.last().is_some_and(|l| l.ends_with(
            "no order: the first design breaks 1 rule(s) beyond the accepted ones, 1 check(s)"
        )),
        "{lines:#?}"
    );
}

#[test]
fn change_names_the_step_that_adds_a_violation_beyond_the_accepted_ones() {
    let args = [
        "change",
        "--accept",
        "change/accepted/accepted.json",
        "change/accepted/from.yaml",
        "change/accepted/moved.yaml",
    ];
    let out = orgspec(&args);
    assert_eq!(out.status.code(), Some(1));
    let lines = text(&out);
    assert!(
        lines.iter().any(
            |l| l.starts_with("blocked: subject_with_two_accountables coffee ")
                && l.ends_with("by move 1: add_link barista->coffee:accountable")
        ),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(
            |l| l.starts_with("blocked: subject_without_accountable coffee ")
                && l.ends_with("by move 2: remove_link lead->coffee:accountable")
        ),
        "{lines:#?}"
    );
    assert!(
        !lines.iter().any(|l| l.contains(" tea ")),
        "the accepted violation blocks nothing: {lines:#?}"
    );
    let mut json_args = args.to_vec();
    json_args.insert(1, "--json");
    let out = orgspec(&json_args);
    assert_eq!(out.status.code(), Some(1));
    let report = json(&out);
    let blocked: Vec<(&str, &str)> = report["blocked"]
        .as_array()
        .expect("blocked")
        .iter()
        .map(|b| {
            (
                b["rule"].as_str().expect("a rule"),
                b["subject"].as_str().expect("a subject"),
            )
        })
        .collect();
    assert_eq!(
        blocked,
        [
            ("subject_with_two_accountables", "coffee"),
            ("subject_without_accountable", "coffee")
        ]
    );
}

#[test]
fn change_reads_the_exceptions_of_its_day_beside_the_accepted_violations() {
    let pair = ["change/excepted/from.yaml", "change/excepted/to.yaml"];
    let types = ["--type-path", "exceptions/types"];
    let recorded = checked(
        "library-2027.json",
        &[types[0], types[1], "--today", "2027-01-01", pair[0]],
    );
    for today in ["2026-06-30", "2026-07-01", "2027-01-01"] {
        let out = orgspec(&[
            "change", types[0], types[1], "--today", today, "--accept", &recorded, pair[0], pair[1],
        ]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{today}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let early = checked(
        "library-2026.json",
        &[types[0], types[1], "--today", "2026-06-30", pair[0]],
    );
    let out = orgspec(&[
        "change",
        types[0],
        types[1],
        "--today",
        "2027-01-01",
        "--accept",
        &early,
        pair[0],
        pair[1],
    ]);
    assert_eq!(out.status.code(), Some(1));
    let lines = text(&out);
    assert!(
        lines
            .iter()
            .any(|l| l
                .starts_with("blocked: agent_decides_only_reversible sorter->disposal:decides ")),
        "an expired exception is no accepted violation: {lines:#?}"
    );
}

#[test]
fn change_refuses_an_accepted_file_it_cannot_read_with_exit_2() {
    for (file, said) in [
        ("change/accepted/other-organization.json", "kiosk"),
        ("change/accepted/from.yaml", "JSON"),
        ("change/accepted/missing.json", "missing.json"),
    ] {
        let out = orgspec(&[
            "change",
            "--accept",
            file,
            "change/accepted/from.yaml",
            "change/accepted/to.yaml",
        ]);
        assert_eq!(out.status.code(), Some(2), "{file}");
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains(said), "{file}: {error}");
    }
}

/// `a` and `b` change from 1 to 2. The design breaks the invented rule while `a` equals `b`:
/// the first and the last design do, every design between them does not. The violation is
/// accepted; once a step took it away, a step that brings it back adds it.
#[test]
fn an_accepted_violation_that_went_away_does_not_come_back() {
    let design = |a: u8, b: u8| {
        node::parse(&format!(
            "format: orgspec-organization/1\norganization: o\nparts:\n  x: {{ block: role, a: {a}, b: {b} }}\n"
        ))
        .expect("YAML")
    };
    let (from, to) = (design(1, 1), design(2, 2));
    let moves = change::diff(&from, &to).expect("moves");
    let field = |doc: &Node, key: &str| {
        doc.get("parts")
            .and_then(|p| p.get("x"))
            .and_then(|x| x.get(key))
            .and_then(Node::as_i64)
    };
    let valid = |doc: &Node| {
        if field(doc, "a") == field(doc, "b") {
            vec![orgspec::check::Violation {
                rule: "invented".to_string(),
                gate: true,
                subject: "x".to_string(),
                message: String::new(),
            }]
        } else {
            Vec::new()
        }
    };
    let accepted = change::Accepted::from([("invented".to_string(), "x".to_string())]);
    let plan = change::plan_accepting(&from, &to, &moves, 100, &accepted, valid);
    let Plan::Blocked {
        applied, refusals, ..
    } = plan
    else {
        panic!("{plan:?}")
    };
    assert_eq!(applied.len(), 1, "{applied:?}");
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].1.rule, "invented");

    let none = change::Accepted::new();
    let plan = change::plan_accepting(&from, &to, &moves, 100, &none, valid);
    assert!(
        matches!(plan, Plan::Broken { .. }),
        "without the accepted violation the first design is broken: {plan:?}"
    );
}
