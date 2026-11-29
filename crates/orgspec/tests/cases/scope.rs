//! A scope of one outside relationship: a decision right (`decides` link), a policy and an
//! assignment can be limited to one relationship part, where a unit was the only scope before.

use super::common::{design, design_with, violated};

#[test]
fn a_decision_right_and_a_policy_may_be_scoped_to_a_relationship() {
    let report = design("scope/designs/relationship-holds.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
}

#[test]
fn a_scope_that_names_neither_a_unit_nor_a_relationship_is_refused() {
    let report = design("scope/designs/relationship-breaks.yaml");
    assert_eq!(
        violated(&report),
        [
            ("unknown_reference", "lead->prices:decides"),
            ("unknown_reference", "terms"),
        ],
        "{:#?}",
        report.violations
    );
    let messages: Vec<&str> = report
        .violations
        .iter()
        .map(|v| v.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "`scope` names `prints`, which is no unit or relationship part",
            "`scope` names `prints`, which is no organization or unit or relationship part",
        ]
    );
}

#[test]
fn an_assignment_may_be_scoped_to_a_relationship() {
    let report = design_with(
        "scope/designs/relationship-holds.yaml",
        "scope/assignments/relationship-holds.yaml",
    );
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
}

#[test]
fn an_assignment_scoped_to_no_relationship_is_refused() {
    let report = design_with(
        "scope/designs/relationship-holds.yaml",
        "scope/assignments/relationship-breaks.yaml",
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
                "unknown_assignment",
                "harbour",
                "an assignment of `desk` names it as its scope and it is no part"
            ),
            (
                "unknown_assignment",
                "prints",
                "an assignment of `lead` names it as its scope and it is a `offering`, not a relationship"
            ),
        ]
    );
    assert!(!report.valid);
}
