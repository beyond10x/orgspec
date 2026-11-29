//! An escalation level names the channel it runs through (`via` on an `escalates` link), and one
//! seat is asked again at a later level.

use super::common::{design, violated};

#[test]
fn an_escalates_link_runs_through_a_channel_and_asks_a_seat_again_later() {
    let report = design("escalation/levels.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
    assert_eq!(report.kpis["escalation_dead_end"], 0);
    assert_eq!(report.kpis["unknown_reference"], 0);
    assert_eq!(report.kpis["unknown_attribute"], 0);
    assert_eq!(report.kpis["unreachable_parts"], 0);
}

#[test]
fn via_on_an_escalates_link_names_a_channel_part() {
    let report = design("escalation/wrong-via.yaml");
    assert_eq!(
        violated(&report),
        [("unknown_reference", "hand->lead:escalates")]
    );
    assert_eq!(
        report.violations[0].message,
        "`via` names `goods`, which is no channel part"
    );
}
