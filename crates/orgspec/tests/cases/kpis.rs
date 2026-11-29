//! How a KPI of a type is read and held: window, aggregation, samples, target, baseline, mode and
//! the links between KPIs.

use orgspec::node::parse;
use orgspec::types::read;
use std::path::Path;

/// Reads a type with one KPI whose extra keys are `extra`.
fn kpi(extra: &str) -> Result<Vec<String>, String> {
    let text = format!(
        "format: orgspec-type/1\ntype: t\nkpis:\n  - {{ id: k, summary: s, block: offering, \
         measures: quality, unit: u, direction: higher, {extra} }}\n"
    );
    let doc = read(&parse(&text)?, "t", Path::new("t.yaml"))?;
    Ok(doc.found.iter().map(|r| r.refusal.to_string()).collect())
}

#[test]
fn every_key_of_a_held_kpi_is_read() {
    let all = "target: 3, operator: at_most, window: 30d, aggregation: p90, min_samples: 20, \
               baseline: 4, tolerance: 0.5, mode: enforce, enforce_from: 2026-12-01, \
               inputs: [a], guardrails: [b]";
    assert_eq!(kpi(all), Ok(vec![]));
}

#[test]
fn a_held_kpi_of_the_wrong_shape_is_not_read() {
    for (extra, wanted) in [
        ("window: weekly", "kpis[0].window: is not a duration"),
        (
            "aggregation: average",
            "kpis[0].aggregation: `average` is none of",
        ),
        (
            "min_samples: 0",
            "kpis[0].min_samples: expected a whole number of at least 1",
        ),
        ("operator: at_least", "kpis[0]: `operator` needs a `target`"),
        (
            "target: 3, operator: over",
            "kpis[0].operator: `over` is none of",
        ),
        ("tolerance: 1", "kpis[0]: `tolerance` needs a `baseline`"),
        (
            "baseline: 2, tolerance: -1",
            "kpis[0].tolerance: expected a number of at least 0",
        ),
        ("baseline: many", "kpis[0].baseline: expected a number"),
        (
            "mode: enforce",
            "kpis[0]: `mode: enforce` needs `enforce_from`",
        ),
        (
            "mode: always",
            "kpis[0].mode: `always` is none of report, enforce",
        ),
        (
            "inputs: [{ a: 1 }]",
            "kpis[0].inputs: expected a value or a list of values",
        ),
    ] {
        let error = kpi(extra).expect_err(extra);
        assert!(error.contains(wanted), "{extra}: {error}");
    }
}

#[test]
fn a_kpi_with_no_direction_is_read_beside_a_kpi_of_the_set() {
    let holds = super::common::type_doc("rules/kpis/beside-holds.yaml");
    assert!(holds.valid, "{:#?}", holds.refusals);
    assert_eq!(holds.kpis, 2);
    let breaks = super::common::type_doc("rules/kpis/beside-breaks.yaml");
    let found: Vec<(&str, &str)> = breaks
        .refusals
        .iter()
        .map(|r| (r.refusal, r.subject.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            ("kpi_links_itself", "unpaired.returns_by_hand"),
            ("unknown_kpi", "unpaired.loans_by_hand"),
        ],
        "{:#?}",
        breaks.refusals
    );
    assert_eq!(
        breaks.refusals[1].message,
        "names `loans_per_day` as the KPI it is read beside, which is no KPI of a type of the set"
    );
    assert_eq!(breaks.exit_code(), 1);
}

#[test]
fn a_kpi_with_no_direction_names_what_it_is_read_beside() {
    let none = "format: orgspec-type/1\ntype: t\nkpis:\n  - { id: k, summary: s, block: offering, \
                measures: quality, unit: u, direction: none }\n";
    let error = read(&parse(none).unwrap(), "t", Path::new("t.yaml")).expect_err("refused");
    assert!(
        error.contains("kpis[0]: `direction: none` needs `beside`, the KPI it is read beside"),
        "{error}"
    );
    let directed = "format: orgspec-type/1\ntype: t\nkpis:\n  - { id: k, summary: s, block: offering, \
                    measures: quality, unit: u, direction: higher, beside: j }\n";
    let error = read(&parse(directed).unwrap(), "t", Path::new("t.yaml")).expect_err("refused");
    assert!(
        error.contains("kpis[0]: `beside` needs `direction: none`"),
        "{error}"
    );
    let baseline = "format: orgspec-type/1\ntype: t\nkpis:\n  - { id: k, summary: s, block: offering, \
                    measures: quality, unit: u, direction: none, beside: j, baseline: 2 }\n";
    let error = read(&parse(baseline).unwrap(), "t", Path::new("t.yaml")).expect_err("refused");
    assert!(
        error.contains("kpis[0]: `baseline` needs `direction: higher` or `lower`"),
        "{error}"
    );
}

#[test]
fn a_baseline_needs_a_direction_to_improve_in() {
    let text = "format: orgspec-type/1\ntype: t\nkpis:\n  - { id: k, summary: s, block: offering, \
                measures: quality, unit: u, direction: target, target: 3, baseline: 2 }\n";
    let error = read(&parse(text).unwrap(), "t", Path::new("t.yaml")).expect_err("refused");
    assert!(
        error.contains("kpis[0]: `baseline` needs `direction: higher` or `lower`"),
        "{error}"
    );
}
