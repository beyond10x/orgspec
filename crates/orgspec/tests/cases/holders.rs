//! The assignments document (`orgspec-assignments/1`) and the rule form `holders` that reads it.

use super::common::{design, design_with, fixtures, violated};
use orgspec::assignments::Assignments;
use std::process::Command;

#[test]
fn without_assignments_a_holders_rule_is_not_read() {
    let report = design("rules/designs/holders-breaks.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert_eq!(
        report.unread,
        ["keeper_does_not_audit", "till_has_two_keepers"]
    );
    assert!(!report.kpis.contains_key("till_has_two_keepers"));
    let last = report.lines().pop().expect("a summary line");
    assert!(
        last.ends_with("2 holders rule(s) not read: no assignments"),
        "{last}"
    );
}

#[test]
fn the_messages_say_who_holds_what() {
    let report = design_with(
        "rules/designs/holders-breaks.yaml",
        "rules/assignments/holders-breaks.yaml",
    );
    let messages: Vec<(&str, &str, &str)> = report
        .violations
        .iter()
        .map(|v| (v.rule.as_str(), v.subject.as_str(), v.message.as_str()))
        .collect();
    assert_eq!(
        messages,
        [
            (
                "keeper_does_not_audit",
                "safe",
                "holder `h2` also holds `check`, which matches {block: position, role: auditor}"
            ),
            (
                "till_has_two_keepers",
                "safe",
                "has 4 holder(s), more than max 3"
            ),
            (
                "till_has_two_keepers",
                "till",
                "has 1 holder(s), fewer than min 2"
            ),
        ]
    );
    assert!(report.unread.is_empty());
}

#[test]
fn an_assignment_of_no_position_is_refused() {
    let report = design_with(
        "rules/designs/holders-holds.yaml",
        "holders/unknown-position.yaml",
    );
    assert_eq!(
        violated(&report),
        [
            ("unknown_assignment", "board"),
            ("unknown_assignment", "shelf")
        ]
    );
    assert!(!report.valid);
}

#[test]
fn assignments_of_another_organization_are_refused() {
    let read =
        Assignments::load(&fixtures().join("holders/other-organization.yaml")).expect("readable");
    let file = fixtures().join("rules/designs/holders-holds.yaml");
    let dirs = [fixtures().join("rules/types")];
    let error = orgspec::check::check_design_with(&file, &dirs, Some(&read)).expect_err("refused");
    assert!(error.contains("`bakery`"), "{error}");
}

#[test]
fn a_document_of_the_wrong_shape_is_not_read() {
    for (file, wanted) in [
        (
            "holders/no-holder.yaml",
            "assignments[0]: missing key `holder`",
        ),
        (
            "holders/unknown-key.yaml",
            "assignments[0]: an assignment has no key `share`",
        ),
        (
            "holders/wrong-format.yaml",
            "unknown format `orgspec-organization/1`",
        ),
    ] {
        let error = Assignments::load(&fixtures().join(file)).expect_err(file);
        assert!(error.contains(wanted), "{file}: {error}");
    }
}

#[test]
fn the_command_reads_assignments_by_flag() {
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_orgspec"))
            .current_dir(fixtures())
            .env_remove("ORGSPEC_TYPE_PATH")
            .args(args)
            .output()
            .expect("orgspec runs")
    };
    let design = "rules/designs/holders-breaks.yaml";
    let with = run(&[
        "check",
        "--type-path",
        "rules/types",
        "--assignments",
        "rules/assignments/holders-breaks.yaml",
        design,
    ]);
    assert_eq!(with.status.code(), Some(1));
    let without = run(&["check", "--type-path", "rules/types", design]);
    assert_eq!(without.status.code(), Some(0));
    let missing = run(&[
        "check",
        "--type-path",
        "rules/types",
        "--assignments",
        "holders/absent.yaml",
        design,
    ]);
    assert_eq!(missing.status.code(), Some(2));
}
