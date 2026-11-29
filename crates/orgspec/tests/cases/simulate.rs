//! `orgspec simulate`: the decision-queue model on several designs under one load.

use super::common::fixtures;
use orgspec_sim::{Inputs, measure_variant};
use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs `orgspec` at the root of the repository, where `organizations/` lies.
fn orgspec(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orgspec"))
        .current_dir(root())
        .env_remove("ORGSPEC_TYPE_PATH")
        .args(args)
        .output()
        .expect("orgspec runs")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const CLINIC_AND_STUDIO: [&str; 8] = [
    "simulate",
    "organizations/clinic.yaml",
    "organizations/studio.yaml",
    "--decision",
    "medication",
    "--decision",
    "priority",
    "--seed",
];

fn clinic_and_studio(seed: &str, json: bool) -> Output {
    let mut args = CLINIC_AND_STUDIO.to_vec();
    args.push(seed);
    if json {
        args.push("--json");
    }
    orgspec(&args)
}

#[test]
fn two_example_designs_print_one_column_each_and_one_row_per_kpi() {
    let out = clinic_and_studio("7", false);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let expected = std::fs::read_to_string(fixtures().join("simulate/clinic-studio-seed-7.txt"))
        .expect("the golden output");
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
}

#[test]
fn the_readings_are_the_model_run_with_each_designs_forum_interval() {
    let out = clinic_and_studio("7", true);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let report: Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
    let load = &report["load"];
    assert_eq!(load["requests_per_day"], 12);
    assert_eq!(load["handling_minutes"], 90);
    assert_eq!(load["days"], 14);
    assert_eq!(load["seed"], 7);
    let designs = report["designs"].as_array().expect("one entry per design");
    assert_eq!(designs.len(), 2);
    for (design, file, class, forum_minutes) in [
        (&designs[0], "organizations/clinic.yaml", "medication", 1440),
        (&designs[1], "organizations/studio.yaml", "priority", 10_080),
    ] {
        assert_eq!(design["file"], file);
        assert_eq!(design["route"]["decisionClass"], class);
        assert_eq!(design["forum_minutes"], forum_minutes);
        let expected = measure_variant(Inputs {
            requests_per_day: 12,
            handling_minutes: 90,
            days: 14,
            seed: 7,
            forum_minutes,
        })
        .unwrap();
        let last = expected.daily.last().unwrap();
        assert_eq!(design["arrived"], last.total_arrived);
        assert_eq!(design["completed"], expected.completed);
        assert_eq!(design["pending"], expected.pending);
        assert_eq!(
            design["mean_wait_minutes"].as_f64(),
            last.run_mean_wait_minutes
        );
        assert_eq!(
            design["decision_latency_seconds"].as_u64(),
            expected.decision_latency_seconds.map(u64::from)
        );
    }
    assert_ne!(designs[0]["completed"], designs[1]["completed"]);
}

#[test]
fn one_seed_gives_the_same_bytes_and_another_seed_other_bytes() {
    for json in [false, true] {
        let first = clinic_and_studio("11", json);
        let second = clinic_and_studio("11", json);
        assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
        assert_eq!(first.stdout, second.stdout);
        assert_ne!(first.stdout, clinic_and_studio("12", json).stdout);
    }
}

#[test]
fn without_a_decision_class_each_design_takes_the_route_its_page_opens_with() {
    let out = orgspec(&[
        "simulate",
        "organizations/clinic.yaml",
        "organizations/bakery-cooperative.yaml",
        "--json",
    ]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let report: Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
    assert_eq!(report["load"]["seed"], 42);
    assert_eq!(report["load"]["days"], 14);
    let classes: Vec<&Value> = report["designs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|design| &design["route"]["decisionClass"])
        .collect();
    assert_eq!(classes, ["purchasing", "purchases"]);
}

#[test]
fn a_design_without_a_decision_route_is_refused_by_name() {
    let fixture = fixtures().join("simulate/no-decisions.yaml");
    let out = orgspec(&[
        "simulate",
        "organizations/clinic.yaml",
        fixture.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let error = stderr(&out);
    assert!(
        error.contains("no-decisions.yaml: the design has no decision route"),
        "{error}"
    );
    assert!(!error.contains("panicked"), "{error}");
}

#[test]
fn a_decision_class_no_route_has_and_a_load_out_of_range_are_refused() {
    let out = orgspec(&[
        "simulate",
        "organizations/clinic.yaml",
        "organizations/studio.yaml",
        "--decision",
        "medication",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let error = stderr(&out);
    assert!(
        error.contains(
            "organizations/studio.yaml: no decision route for medication; its classes: priority, spend"
        ),
        "{error}"
    );

    let fixture = fixtures().join("simulate/unscheduled-forum.yaml");
    let out = orgspec(&["simulate", fixture.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let error = stderr(&out);
    assert!(
        error.contains(
            "unscheduled-forum.yaml: the forum gathering of admit has no meeting interval the model takes"
        ),
        "{error}"
    );

    let out = orgspec(&[
        "simulate",
        "organizations/clinic.yaml",
        "--requests-per-day",
        "0",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        stderr(&out).contains("requests_per_day must be between 1 and 100 (got 0)"),
        "{}",
        stderr(&out)
    );
}
