//! Decision rights and classes: a right held by any one of several positions (G21), a
//! default wait per class (G23), a seat held by an outside organization and an outside party
//! consulted on a decision class (G24).

use super::common::{design, violated};

fn messages(report: &orgspec::check::DesignReport) -> Vec<&str> {
    report
        .violations
        .iter()
        .map(|v| v.message.as_str())
        .collect()
}

#[test]
fn a_reversible_class_names_the_wait_before_its_default_is_taken() {
    let report = design("decision/designs/wait-holds.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
}

#[test]
fn a_default_wait_on_an_irreversible_class_or_of_no_duration_is_refused() {
    let report = design("decision/designs/wait-breaks.yaml");
    assert_eq!(
        violated(&report),
        [("bad_value", "close"), ("bad_value", "paper")],
        "{:#?}",
        report.violations
    );
    assert_eq!(
        messages(&report),
        [
            "`default_wait: 7d` names a wait before a default, and the class is not reversible",
            "`default_wait: soon` is not a duration such as 90s, 15m, 24h, 7d or 2w",
        ]
    );
}

#[test]
fn decides_links_marked_any_of_are_one_decider_of_the_class() {
    let report = design("decision/designs/any-of-holds.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
    assert_eq!(report.kpis["class_with_two_deciders"], 0);
}

#[test]
fn any_of_beside_another_decider_in_another_mode_or_off_a_decision_right_is_refused() {
    let report = design("decision/designs/any-of-breaks.yaml");
    assert_eq!(
        violated(&report),
        [
            ("bad_value", "day->head:reports_to"),
            ("bad_value", "head->paper:decides"),
            ("class_with_two_deciders", "flour"),
            ("class_with_two_deciders", "stock"),
        ],
        "{:#?}",
        report.violations
    );
    assert_eq!(
        messages(&report),
        [
            "`any_of` is read only on a `decides` link",
            "`any_of: often` is neither true nor false",
            "2 deciders for the whole organization: head; any one of day, night",
            "2 deciders for the whole organization: any one of night (consent); any one of day (sole)",
        ]
    );
}

#[test]
fn a_seat_held_by_an_outside_organization_and_an_outside_party_consulted_on_a_class() {
    let report = design("decision/designs/outside-holds.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
}

#[test]
fn a_seat_marked_outside_names_a_relationship_part() {
    let report = design("decision/designs/outside-breaks.yaml");
    assert_eq!(
        violated(&report),
        [("unknown_reference", "bookkeeper")],
        "{:#?}",
        report.violations
    );
    assert_eq!(
        messages(&report),
        ["`outside` names `board`, which is no relationship part"]
    );
}
