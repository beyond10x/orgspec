//! A position held by a service (`held_by: service`): the checker accepts it, a service needs an
//! accountable human as an agent does, its seats are no agent seats, and a selector matches it
//! only when it names `service`.

use super::common::{design, type_doc, violated};

#[test]
fn a_position_held_by_a_service_that_answers_to_a_human_is_valid() {
    let report = design("service/designs/held.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
    let m = &report.measures;
    assert_eq!((m.positions, m.seats), (2, 3));
    assert_eq!(
        m.agent_seats, 0.0,
        "the seats of a service are no agent seats"
    );
}

#[test]
fn a_kind_may_fix_held_by_to_service() {
    let report = type_doc("service/types/served.yaml");
    assert!(report.refusals.is_empty(), "{:#?}", report.refusals);
}

#[test]
fn a_service_answers_to_a_human_and_a_selector_matches_it_only_by_name() {
    let report = design("service/designs/deciding.yaml");
    let mut found = violated(&report);
    found.sort();
    assert_eq!(
        found,
        [
            ("agent_without_accountable_human", "head"),
            ("agent_without_accountable_human", "scale"),
            ("head_is_human", "head"),
            ("service_decides_nothing", "scale->recipe:decides"),
        ],
        "{:#?}",
        report.violations
    );
    assert_eq!(report.kpis["agent_position_escalates"], 0);
    assert_eq!(report.kpis["bad_value"], 0);
}
