//! `orgspec simulate`: the work model on the processes of several designs under one load.

use super::common::fixtures;
use orgspec_sim::Profile;
use orgspec_sim::work::{
    Activity, Escalation, Organization, Position, Process, Step, WorkLoad, run,
};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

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

/// Runs `orgspec simulate` on fixtures of `simulate/` under seed 7, with `extra` arguments.
fn claims(files: &[&str], extra: &[&str]) -> Output {
    let paths: Vec<String> = files
        .iter()
        .map(|file| fixtures().join("simulate").join(file).display().to_string())
        .collect();
    let mut args = vec!["simulate"];
    args.extend(paths.iter().map(String::as_str));
    args.extend(["--seed", "7"]);
    args.extend(extra);
    orgspec(&args)
}

fn report(out: &Output) -> Value {
    assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
    serde_json::from_slice(&out.stdout).expect("JSON on stdout")
}

const PAIR: [&str; 2] = ["work-human.yaml", "work-agents.yaml"];

#[test]
fn thirty_three_agent_seats_on_the_work_role_change_the_work_and_not_the_decisions() {
    let report = report(&claims(&PAIR, &["--json"]));
    let designs = report["designs"].as_array().expect("designs");
    let decisions = |design: &Value| {
        let mut design = design.clone();
        let object = design.as_object_mut().expect("an object");
        object.remove("file");
        object.remove("work");
        design
    };
    assert_eq!(decisions(&designs[0]), decisions(&designs[1]));
    let (human, agents) = (&designs[0]["work"], &designs[1]["work"]);
    assert_eq!(human["arrived"], agents["arrived"]);
    assert_ne!(human, agents);
    let number = |work: &Value, kpi: &str| work[kpi].as_f64().expect(kpi);
    assert!(number(agents, "throughput_per_day") > number(human, "throughput_per_day"));
    assert!(number(agents, "backlog") < number(human, "backlog"));
    assert!(number(agents, "lead_time_median_minutes") < number(human, "lead_time_median_minutes"));

    let out = claims(&PAIR, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = String::from_utf8_lossy(&out.stdout);
    let (decision_table, work_table) = text.split_once("\n\n").expect("two tables");
    for line in decision_table.lines().skip(2) {
        let cells: Vec<&str> = line.split_whitespace().skip(1).collect();
        assert_eq!(cells.len(), 2, "{line}");
        assert_eq!(cells[0], cells[1], "{line}");
    }
    let throughput = work_table
        .lines()
        .find(|line| line.starts_with("throughput_per_day "))
        .expect("a throughput row");
    let cells: Vec<&str> = throughput.split_whitespace().skip(1).collect();
    assert_ne!(cells[0], cells[1]);
}

/// The positions and the process of `work-agents.yaml`, in the order of their part names.
fn claims_office() -> Organization {
    let position = |name: &str, role: &str, seats: u32, profile: Profile| Position {
        name: name.into(),
        role: role.into(),
        unit: Some("intake".into()),
        seats,
        profile,
        escalation: None,
    };
    let mut clerk = position("clerk", "clerk_role", 3, Profile::HUMAN);
    clerk.escalation = Some(Escalation {
        to: Some(2),
        after_minutes: 240,
    });
    let step = |role: &str, activity: Activity| Step {
        role: role.into(),
        activity,
    };
    Organization {
        positions: vec![
            clerk,
            position("clerk_agent", "clerk_role", 33, Profile::AGENT),
            position("lead", "lead_role", 2, Profile::HUMAN),
        ],
        processes: vec![Process {
            name: "claim".into(),
            unit: Some("intake".into()),
            steps: vec![
                step("clerk_role", Activity::Do),
                step("lead_role", Activity::Review),
                step("clerk_role", Activity::Do),
            ],
        }],
    }
}

#[test]
fn the_work_reading_is_the_model_run_on_the_positions_and_processes_of_the_design() {
    let report = report(&claims(&["work-agents.yaml"], &["--json"]));
    let load = WorkLoad {
        items_per_day: 24,
        step_minutes: 30,
        days: 14,
        seed: 7,
    };
    assert_eq!(
        report["work_load"],
        json!({ "items_per_day": 24, "step_minutes": 30, "days": 14, "seed": 7 })
    );
    let expected = run(&claims_office(), load).expect("a valid organization");
    assert_eq!(
        report["designs"][0]["work"],
        serde_json::to_value(&expected).expect("the reading as JSON")
    );
    assert_eq!(expected.units.len(), 1);
    assert_eq!(
        expected
            .roles
            .iter()
            .map(|role| role.name.as_str())
            .collect::<Vec<_>>(),
        ["clerk_role", "lead_role"]
    );
    assert!(expected.escalations > 0);
    assert!(expected.handoffs > 0);

    let busier = report_of(
        &["work-agents.yaml"],
        &["--items-per-day", "60", "--step-minutes", "45"],
    );
    let expected = run(
        &claims_office(),
        WorkLoad {
            items_per_day: 60,
            step_minutes: 45,
            ..load
        },
    )
    .unwrap();
    assert_eq!(
        busier["designs"][0]["work"],
        serde_json::to_value(&expected).unwrap()
    );
}

fn report_of(files: &[&str], extra: &[&str]) -> Value {
    let mut extra = extra.to_vec();
    extra.push("--json");
    report(&claims(files, &extra))
}

#[test]
fn the_work_table_has_rows_per_design_unit_and_role() {
    let out = claims(&PAIR, &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("\n\nwork: 24 items/day per process, 30 min a step, 14 days, seed 7\n"),
        "{text}"
    );
    for row in [
        "processes",
        "items_arrived",
        "items_completed",
        "throughput_per_day",
        "backlog",
        "lead_time_median_minutes",
        "lead_time_p90_minutes",
        "escalation_rate",
        "steps_reworked",
        "handoffs",
        "escalations",
        "unit:intake.throughput_per_day",
        "unit:intake.backlog",
        "unit:intake.lead_time_median_minutes",
        "unit:intake.lead_time_p90_minutes",
        "unit:intake.escalation_rate",
        "role:clerk_role.throughput_per_day",
        "role:lead_role.escalation_rate",
    ] {
        let line = text
            .lines()
            .find(|line| line.split_whitespace().next() == Some(row))
            .unwrap_or_else(|| panic!("no row {row} in\n{text}"));
        assert_eq!(line.split_whitespace().count(), 3, "{line}");
    }
}

#[test]
fn without_work_items_the_output_is_the_decision_reading_alone() {
    let golden = std::fs::read_to_string(fixtures().join("simulate/clinic-studio-seed-7.txt"))
        .expect("the golden output");
    let (decisions, work) = golden
        .split_once("\n\n")
        .expect("a work table in the golden output");
    assert!(work.starts_with("work: "), "{work}");
    let args = [
        "simulate",
        "organizations/clinic.yaml",
        "organizations/studio.yaml",
        "--decision",
        "medication",
        "--decision",
        "priority",
        "--seed",
        "7",
        "--items-per-day",
        "0",
    ];
    let out = orgspec(&args);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{decisions}\n")
    );

    let mut json = args.to_vec();
    json.push("--json");
    let report = report(&orgspec(&json));
    assert!(report.get("work_load").is_none());
    for design in report["designs"].as_array().unwrap() {
        assert!(design.get("work").is_none(), "{design}");
    }
}

#[test]
fn a_work_load_out_of_range_and_a_holder_without_a_profile_are_refused() {
    for (flag, value, message) in [
        (
            "--items-per-day",
            "101",
            "items_per_day must be between 0 and 100 (got 101)",
        ),
        (
            "--step-minutes",
            "0",
            "step_minutes must be between 1 and 480 (got 0)",
        ),
    ] {
        let out = claims(&["work-human.yaml"], &[flag, value]);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(stderr(&out).contains(message), "{}", stderr(&out));
    }

    let out = claims(&["work-unknown-holder.yaml"], &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let error = stderr(&out);
    assert!(
        error.contains(
            "work-unknown-holder.yaml: the position clerk is held by robot; the model has profiles for human, agent, mixed, service"
        ),
        "{error}"
    );
}
