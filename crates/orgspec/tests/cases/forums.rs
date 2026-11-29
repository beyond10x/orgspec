//! A forum that convenes several parts and parties outside the organization, a forum that only
//! informs, and an escalation that ends at a party outside the organization.

use super::common::{design, fixtures, violated};
use orgspec::routes::Decisions;
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn a_forum_convenes_several_units_and_one_that_settles_nothing_is_reached() {
    let report = design("forums/several.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
    assert_eq!(report.kpis["unreachable_parts"], 0);
    assert_eq!(report.kpis["unknown_reference"], 0);
}

#[test]
fn an_escalation_that_ends_at_a_party_outside_the_organization_has_an_end() {
    let report = design("forums/several.yaml");
    assert_eq!(report.kpis["escalation_dead_end"], 0);
}

#[test]
fn convenes_names_own_parts_and_outside_names_relationships() {
    let report = design("forums/wrong-parts.yaml");
    assert_eq!(
        violated(&report),
        [
            ("unknown_reference", "weekly"),
            ("unknown_reference", "weekly"),
        ]
    );
    let messages: Vec<&str> = report
        .violations
        .iter()
        .map(|v| v.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "`convenes` names `goods`, which is no organization or unit or position part",
            "`outside` names `owners`, which is no relationship part",
        ]
    );
}

#[test]
fn a_forum_of_several_units_routes_the_class_it_settles() {
    let decisions = Decisions::load(&fixtures().join("forums/several.yaml")).expect("read");
    let routes = decisions.routes();
    let plan: Vec<_> = routes
        .iter()
        .filter(|route| route.decision_class == "plan")
        .collect();
    assert_eq!(plan.len(), 1, "{routes:#?}");
    assert_eq!(plan[0].forum, Some("weekly"));
    assert_eq!(plan[0].forum_minutes(), Some(7 * 24 * 60));
}

#[test]
fn simulate_runs_the_route_of_a_forum_of_several_units() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new(env!("CARGO_BIN_EXE_orgspec"))
        .current_dir(&root)
        .env_remove("ORGSPEC_TYPE_PATH")
        .args([
            "simulate",
            "crates/orgspec/tests/fixtures/forums/several.yaml",
            "--decision",
            "plan",
            "--json",
        ])
        .output()
        .expect("orgspec runs");
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report: Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
    let design = &report["designs"][0];
    assert_eq!(design["route"]["forum"], "weekly");
    assert_eq!(design["forum_minutes"], 7 * 24 * 60);
}
