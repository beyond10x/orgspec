//! Dated exceptions from the rules of a design's types.

use super::common::{design_on, fixtures, violated};
use orgspec::check::{DesignReport, check_design_on, day_of, is_day, today};

const EXCEPTED: &str = "exceptions/designs/excepted.yaml";
const FORBID: (&str, &str) = ("agent_decides_only_reversible", "sorter->disposal:decides");
const FORUM: (&str, &str) = ("forum_meets_weekly", "yearly");

/// The rule and the subject of every excepted violation, in the order of the report.
fn excepted(report: &DesignReport) -> Vec<(&str, &str)> {
    report
        .excepted
        .iter()
        .map(|e| (e.rule.as_str(), e.subject.as_str()))
        .collect()
}

#[test]
fn an_exception_that_has_not_expired_takes_its_violation_out_of_the_gate() {
    let report = design_on(EXCEPTED, "2026-06-30");
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
    assert_eq!(excepted(&report), [FORBID, FORUM]);
    assert!(report.valid);
    assert_eq!(report.exit_code(), 0);
    assert_eq!(report.kpis["agent_decides_only_reversible"], 0);
    assert_eq!(report.kpis["forum_meets_weekly"], 0);
    let first = &report.excepted[0];
    assert!(first.gate);
    assert_eq!(first.expires, "2026-12-31");
    assert_eq!(
        first.reason,
        "The agent sorts the disposal list until a second librarian is seated."
    );
    let lines = report.lines();
    assert_eq!(lines.len(), 3, "{lines:#?}");
    assert_eq!(
        lines[0],
        "agent_decides_only_reversible sorter->disposal:decides no link carrying decides may run \
         from {block: position, held_by: agent} to {block: decision_class, reversible: false} \
         (excepted until 2026-12-31: The agent sorts the disposal list until a second librarian \
         is seated.)"
    );
    assert!(
        lines[2].ends_with("0 violation(s) in 0 gate(s), 0 not gated, 2 excepted"),
        "{lines:#?}"
    );
}

#[test]
fn an_exception_holds_through_its_expiry_day_and_counts_as_none_after_it() {
    let report = design_on(EXCEPTED, "2026-12-31");
    assert_eq!(violated(&report), [FORUM]);
    assert_eq!(excepted(&report), [FORBID]);
    assert!(!report.valid);
    assert_eq!(report.exit_code(), 1);
    assert_eq!(report.kpis["forum_meets_weekly"], 1);
    let last = report.lines().last().cloned().unwrap_or_default();
    assert!(
        last.ends_with("1 violation(s) in 1 gate(s), 0 not gated, 1 excepted"),
        "{last}"
    );

    let report = design_on(EXCEPTED, "2027-01-01");
    assert_eq!(violated(&report), [FORBID, FORUM]);
    assert!(report.excepted.is_empty());
    assert_eq!(report.exit_code(), 1);
    let last = report.lines().last().cloned().unwrap_or_default();
    assert!(
        last.ends_with("2 violation(s) in 2 gate(s), 0 not gated"),
        "{last}"
    );
}

#[test]
fn an_exception_that_names_no_rule_of_the_types_or_no_part_is_refused() {
    let report = design_on("exceptions/designs/unknown.yaml", "2026-06-30");
    assert_eq!(
        violated(&report),
        [
            ("unknown_exception", "cellar"),
            ("unknown_exception", "sorter"),
            ("unknown_exception", "sorter"),
        ]
    );
    assert!(report.excepted.is_empty());
    assert_eq!(report.exit_code(), 1);
    let messages: Vec<&str> = report
        .violations
        .iter()
        .map(|v| v.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "an exception from `agent_decides_only_reversible` names it, and it is no part or link of the design",
            "an exception names `agent_decides_nothing`, which is no rule of the design's types",
            "an exception names `unreachable_parts`, which is no rule of the design's types",
        ]
    );
}

#[test]
fn an_exception_without_the_shape_of_the_format_cannot_be_read() {
    for (file, reason) in [
        (
            "unreadable/exception-without-reason.yaml",
            "exceptions[0]: missing key `reason`",
        ),
        (
            "unreadable/exception-bad-date.yaml",
            "exceptions[0].expires: expected a date such as 2026-12-31",
        ),
    ] {
        let error = check_design_on(&fixtures().join(file), &[], None, "2026-06-30")
            .expect_err("cannot be read");
        assert_eq!(error, reason, "{file}");
    }
}

#[test]
fn today_is_a_day_of_the_calendar_read_off_the_clock() {
    assert_eq!(day_of(0), "1970-01-01");
    assert_eq!(day_of(11_016), "2000-02-29");
    assert_eq!(day_of(19_723), "2024-01-01");
    assert_eq!(day_of(20_786), "2026-11-29");
    for day in ["2026-11-29", "2024-02-29", "2026-12-31"] {
        assert!(is_day(day), "{day}");
    }
    for day in [
        "2026-02-29",
        "2026-13-01",
        "2026-11-31",
        "2026-1-01",
        "26-11-29",
    ] {
        assert!(!is_day(day), "{day}");
    }
    let now = today();
    assert!(is_day(&now) && now.as_str() >= "2026-11-29", "{now}");
}
