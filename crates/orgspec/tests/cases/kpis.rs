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

/// The refusals of a type with one KPI whose extra keys are `extra`, once the set is checked.
fn refused(extra: &str) -> Vec<(String, String)> {
    let text = format!(
        "format: orgspec-type/1\ntype: t\nkinds:\n  clerk: {{ block: role }}\nkpis:\n  - {{ id: k, \
         summary: s, block: offering, measures: quality, unit: u, direction: higher, {extra} }}\n"
    );
    let doc = read(&parse(&text).unwrap(), "t", Path::new("t.yaml")).expect(extra);
    let set = orgspec::typeset::TypeSet { types: vec![doc] };
    set.refusals()
        .into_iter()
        .map(|r| (r.refusal.to_string(), r.message))
        .collect()
}

#[test]
fn a_kpi_names_the_position_that_owns_it() {
    let owned = super::common::type_doc("structure/types/owned.yaml");
    assert!(owned.valid, "{:#?}", owned.refusals);
    let holds = super::common::design("structure/owned/holds.yaml");
    assert!(holds.valid, "{:#?}", holds.violations);
    assert_eq!(holds.kpis["kpi_without_owner"], 0);
    assert_eq!(
        holds.owners,
        std::collections::BTreeMap::from([(
            "loaves_per_day".to_string(),
            vec!["head".to_string(), "night".to_string()]
        )])
    );
    let breaks = super::common::design("structure/designs/kpi_without_owner.yaml");
    assert_eq!(
        super::common::violated(&breaks),
        [("kpi_without_owner", "bakery")]
    );
    assert_eq!(
        breaks.violations[0].message,
        "the KPI `loaves_per_day` of type `owned` names its owner \
         {block: position, role_kind: baker}, and no position matches"
    );
    assert_eq!(breaks.owners["loaves_per_day"], Vec::<String>::new());
    assert_eq!(breaks.exit_code(), 1);
}

#[test]
fn an_owner_is_a_selector_of_positions() {
    assert_eq!(refused("owner: { role_kind: clerk, held_by: human }"), []);
    assert_eq!(refused("owner: { block: position }"), []);
    let unknown = refused("owner: { role_kind: teller }");
    assert_eq!(unknown.len(), 1, "{unknown:?}");
    assert_eq!(unknown[0].0, "unknown_kind");
    let field = refused("owner: { nature: line }");
    assert_eq!(field.len(), 1, "{field:?}");
    assert_eq!(field[0].0, "unknown_key");
    let error = kpi("owner: { block: unit }").expect_err("refused");
    assert!(
        error.contains("kpis[0].owner.block: an owner is a position, and `unit` is no position"),
        "{error}"
    );
    let error = kpi("owner: lead").expect_err("refused");
    assert!(error.contains("kpis[0].owner: expected a map"), "{error}");
}

#[test]
fn a_kpi_states_its_stage_and_a_baseline_not_measured_yet() {
    let staged = super::common::type_doc("rules/kpis/status-holds.yaml");
    assert!(staged.valid, "{:#?}", staged.refusals);
    assert_eq!(staged.kpis, 3);
    for extra in [
        "baseline: unmeasured",
        "baseline: unmeasured, status: draft, since: 2026-11-02",
        "status: report, since: 2026-11-02",
        "status: enforce, since: 2026-11-02",
        "status: enforce, since: 2026-11-02, mode: enforce, enforce_from: 2026-11-01",
        "status: report, since: 2026-11-02, mode: enforce, enforce_from: 2026-11-03",
        "status: draft, since: 2026-11-02, mode: report",
        "baseline: unmeasured, mode: enforce, enforce_from: 2027-01-01",
    ] {
        assert_eq!(kpi(extra), Ok(vec![]), "{extra}");
    }
}

#[test]
fn a_stage_that_is_unknown_undated_or_against_the_mode_is_refused() {
    for (extra, wanted) in [
        (
            "status: live, since: 2026-11-02",
            "kpis[0].status: `live` is none of draft, report, enforce",
        ),
        (
            "since: 2026-11-02",
            "kpis[0]: `since` needs a `status`, the stage it dates",
        ),
        (
            "status: report",
            "kpis[0]: `status` needs `since`, the day the KPI took that stage",
        ),
        (
            "status: report, since: 2026-11-31",
            "kpis[0].since: expected a date such as 2026-12-01",
        ),
        (
            "baseline: unmeasured, tolerance: 0.5",
            "kpis[0]: `tolerance` needs a measured `baseline`; `unmeasured` has no number to fall back from",
        ),
        (
            "baseline: unmeasured, status: enforce, since: 2026-11-02",
            "kpis[0]: `status: enforce` needs a measured `baseline`; `unmeasured` has no number to hold",
        ),
        (
            "status: enforce, since: 2026-11-02, mode: report",
            "kpis[0]: `status: enforce` contradicts `mode: report`",
        ),
        (
            "status: enforce, since: 2026-11-02, mode: enforce, enforce_from: 2026-12-01",
            "kpis[0]: `status: enforce` since 2026-11-02 is before `enforce_from` 2026-12-01",
        ),
        (
            "status: report, since: 2026-11-02, mode: enforce, enforce_from: 2026-11-02",
            "kpis[0]: `status: report` since 2026-11-02 and `enforce_from` 2026-11-02: the KPI is enforced by then",
        ),
        (
            "baseline: unknown",
            "kpis[0].baseline: expected a number or `unmeasured`",
        ),
    ] {
        let error = kpi(extra).expect_err(extra);
        assert!(error.contains(wanted), "{extra}: {error}");
    }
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
