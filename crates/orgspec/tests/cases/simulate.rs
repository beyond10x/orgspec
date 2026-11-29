//! `orgspec simulate`: the decision-queue model on several designs under one load.

use super::common::fixtures;
use orgspec_sim::{HeldBy, Inputs, Profile, Staffing, measure_staffed};
use serde_json::{Value, json};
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
    for (design, file, class, forum_minutes, seats) in [
        (
            &designs[0],
            "organizations/clinic.yaml",
            "medication",
            1440,
            4,
        ),
        (
            &designs[1],
            "organizations/studio.yaml",
            "priority",
            10_080,
            1,
        ),
    ] {
        assert_eq!(design["file"], file);
        assert_eq!(design["route"]["decisionClass"], class);
        assert_eq!(design["forum_minutes"], forum_minutes);
        assert_eq!(design["held_by"], "human");
        assert_eq!(design["seats"], seats);
        let profile = HeldBy::Human.profile();
        assert_eq!(
            design["profile"],
            serde_json::to_value(profile).expect("the profile as JSON")
        );
        let expected = measure_staffed(
            Inputs {
                requests_per_day: 12,
                handling_minutes: 90,
                days: 14,
                seed: 7,
                forum_minutes,
            },
            Staffing { seats, profile },
        )
        .unwrap();
        let last = expected.daily.last().unwrap();
        assert_eq!(design["arrived"], last.total_arrived);
        assert_eq!(design["completed"], expected.completed);
        assert_eq!(design["pending"], expected.pending);
        assert_eq!(design["reworked"], expected.reworked);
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

/// Runs `orgspec simulate` on desk fixtures under seed 7, with `extra` arguments.
fn desks(files: &[&str], extra: &[&str]) -> Output {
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

fn designs(out: &Output) -> Vec<Value> {
    assert_eq!(out.status.code(), Some(0), "{}", stderr(out));
    let report: Value = serde_json::from_slice(&out.stdout).expect("JSON on stdout");
    report["designs"].as_array().expect("designs").clone()
}

#[test]
fn moving_the_deciders_seat_from_human_to_agent_changes_the_readings() {
    let pair = ["desk-human.yaml", "desk-agent.yaml"];
    let out = desks(&pair, &["--json"]);
    let read = designs(&out);
    assert_eq!(
        (&read[0]["held_by"], &read[1]["held_by"]),
        (&"human".into(), &"agent".into())
    );
    assert_eq!(read[0]["arrived"], read[1]["arrived"]);
    let number = |design: &Value, kpi: &str| design[kpi].as_u64().expect(kpi);
    assert!(number(&read[1], "completed") > number(&read[0], "completed"));
    assert!(
        number(&read[1], "decision_latency_seconds") < number(&read[0], "decision_latency_seconds")
    );
    assert_ne!(read[0]["mean_wait_minutes"], read[1]["mean_wait_minutes"]);
    for json in [&["--json"][..], &[]] {
        let first = desks(&pair, json);
        assert_eq!(first.status.code(), Some(0), "{}", stderr(&first));
        assert_eq!(first.stdout, desks(&pair, json).stdout);
    }
}

#[test]
fn a_decider_held_by_a_service_takes_the_service_profile() {
    let read = designs(&desks(
        &["desk-agent.yaml", "desk-service.yaml"],
        &["--json"],
    ));
    assert_eq!(read[1]["held_by"], "service");
    let profile = HeldBy::Service.profile();
    assert_eq!(profile, Profile::SERVICE);
    assert_eq!(
        read[1]["profile"],
        serde_json::to_value(profile).expect("the profile as JSON")
    );
    let expected = measure_staffed(
        Inputs {
            requests_per_day: 12,
            handling_minutes: 90,
            days: 14,
            seed: 7,
            forum_minutes: 0,
        },
        Staffing { seats: 1, profile },
    )
    .unwrap();
    assert_eq!(read[1]["completed"], expected.completed);
    assert_eq!(read[1]["reworked"], expected.reworked);
    let number = |design: &Value, kpi: &str| design[kpi].as_u64().expect(kpi);
    assert_eq!(read[0]["arrived"], read[1]["arrived"]);
    assert!(number(&read[1], "reworked") < number(&read[0], "reworked"));
}

#[test]
fn seats_of_the_decider_serve_in_parallel() {
    let read = designs(&desks(
        &["desk-human.yaml", "desk-three-seats.yaml"],
        &["--json"],
    ));
    assert_eq!(
        (&read[0]["seats"], &read[1]["seats"]),
        (&1.into(), &3.into())
    );
    let number = |design: &Value, kpi: &str| design[kpi].as_u64().expect(kpi);
    assert!(number(&read[1], "completed") > number(&read[0], "completed"));
    assert!(
        number(&read[1], "decision_latency_seconds") < number(&read[0], "decision_latency_seconds")
    );
}

#[test]
fn the_table_has_a_row_for_the_holder_kind_the_seats_and_the_reworked_decisions() {
    let out = desks(&["desk-human.yaml", "desk-agent.yaml"], &[]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let text = String::from_utf8_lossy(&out.stdout);
    let row = |name: &str| {
        text.lines()
            .find(|line| line.split_whitespace().next() == Some(name))
            .unwrap_or_else(|| panic!("no row {name} in\n{text}"))
            .split_whitespace()
            .skip(1)
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    assert_eq!(row("held_by"), ["human", "agent"]);
    assert_eq!(row("seats"), ["1", "1"]);
    assert_eq!(row("reworked").len(), 2);
}

#[test]
fn a_holder_kind_without_a_profile_is_refused_by_name() {
    let out = desks(&["desk-unknown-holder.yaml"], &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let error = stderr(&out);
    assert!(
        error.contains(
            "desk-unknown-holder.yaml: the decider reviewer is held by robot; the model has profiles for human, agent, mixed, service"
        ),
        "{error}"
    );

    let out = desks(&["desk-no-seat.yaml"], &[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let error = stderr(&out);
    assert!(
        error.contains(
            "desk-no-seat.yaml: the decider reviewer has 0 seats; the model takes 1 to 100"
        ),
        "{error}"
    );
}

/// The load a page and the command are compared under, none of it a default of either.
const PAGE_LOAD: [(&str, u32); 4] = [
    ("--requests-per-day", 20),
    ("--handling-minutes", 45),
    ("--days", 21),
    ("--seed", 3),
];

/// The readings an example page shows for `route`, an entry of its route data, under
/// [`PAGE_LOAD`]: the page passes the route's meeting interval, `heldBy` and `seats` to the wasm
/// exports, called here natively. The playback (`begin_decisions`, then `advance_day` to the
/// last day) gives arrived, completed, pending and the mean wait; the experiment
/// (`measure_variant`) gives the decision latency and the reworked decisions.
fn page_readings(route: &Value) -> Value {
    let [rate, handling, days, seed] = PAGE_LOAD.map(|(_, value)| value);
    let forum = if route["forum"].is_null() {
        0
    } else {
        route["cadenceMinutes"]
            .as_f64()
            .expect("a meeting interval") as u32
    };
    let held_by = route["heldBy"]
        .as_str()
        .expect("the route data carries heldBy");
    let seats = u32::try_from(
        route["seats"]
            .as_u64()
            .expect("the route data carries seats"),
    )
    .expect("seats");
    let mut run =
        orgspec_sim::page::begin_decisions(rate, handling, days, seed, forum, held_by, seats)
            .expect("the page starts a run");
    let mut last = Value::Null;
    while let Some(day) = run.advance_day_json().expect("a day") {
        last = serde_json::from_str(&day).expect("a day as JSON");
    }
    let measured: Value = serde_json::from_str(
        &orgspec_sim::page::measure_variant(rate, handling, days, seed, forum, held_by, seats)
            .expect("the page measures a variant"),
    )
    .expect("a measurement as JSON");
    json!({
        "held_by": held_by,
        "seats": seats,
        "forum_minutes": forum,
        "arrived": last["total_arrived"],
        "completed": last["total_completed"],
        "pending": last["pending"],
        "mean_wait_minutes": last["run_mean_wait_minutes"],
        "experiment": {
            "completed": measured["completed"],
            "pending": measured["pending"],
            "reworked": measured["reworked"],
            "decision_latency_seconds": measured["decision_latency_seconds"],
        },
    })
}

/// The same readings from `orgspec simulate --json --decision <class>` on `file` under
/// [`PAGE_LOAD`], and the route it ran; none when the command refuses the route because its
/// forum has no meeting interval the model takes, a route the page does not run either.
fn command_readings(file: &str, class: &str) -> Option<(Value, Value)> {
    let mut args = vec![
        "simulate".to_string(),
        file.to_string(),
        "--json".into(),
        "--decision".into(),
        class.into(),
    ];
    for (flag, value) in PAGE_LOAD {
        args.extend([flag.to_string(), value.to_string()]);
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = orgspec(&args);
    if out.status.code() == Some(2) {
        let error = stderr(&out);
        assert!(
            error.contains("has no meeting interval the model takes"),
            "{error}"
        );
        return None;
    }
    let read = designs(&out).remove(0);
    let readings = json!({
        "held_by": read["held_by"],
        "seats": read["seats"],
        "forum_minutes": read["forum_minutes"],
        "arrived": read["arrived"],
        "completed": read["completed"],
        "pending": read["pending"],
        "mean_wait_minutes": read["mean_wait_minutes"],
        "experiment": {
            "completed": read["completed"],
            "pending": read["pending"],
            "reworked": read["reworked"],
            "decision_latency_seconds": read["decision_latency_seconds"],
        },
    });
    Some((read["route"].clone(), readings))
}

/// The entry of `page_routes` that is the route `route` of the command, read as the page reads
/// it: the route fields and the holder of its decider.
fn page_route<'a>(page_routes: &'a Value, route: &Value, file: &str) -> &'a Value {
    page_routes
        .as_array()
        .expect("the routes of a page")
        .iter()
        .find(|candidate| {
            let mut fields = (*candidate).clone();
            let fields = fields.as_object_mut().expect("a route");
            fields.remove("heldBy");
            fields.remove("seats");
            Value::Object(fields.clone()) == *route
        })
        .unwrap_or_else(|| panic!("{file}: the page has no route {route}"))
}

#[test]
fn a_page_and_the_command_give_the_same_readings_for_one_design_load_and_seed() {
    let generated = root().join("website/src/generated/decision-routes.json");
    let by_page: Value =
        serde_json::from_str(&std::fs::read_to_string(&generated).expect("the route data"))
            .expect("the route data as JSON");
    let mut compared = Vec::new();
    let mut refused = 0;
    // Every decision class of a design: the route the command runs for it, and the same route
    // on the page.
    let mut compare = |file: &str, routes: &Value| {
        let mut classes: Vec<&str> = routes
            .as_array()
            .expect("the routes of a page")
            .iter()
            .map(|route| route["decisionClass"].as_str().expect("a class"))
            .collect();
        classes.dedup();
        for class in classes {
            let Some((route, command)) = command_readings(file, class) else {
                refused += 1;
                continue;
            };
            let page = page_readings(page_route(routes, &route, file));
            assert_eq!(page, command, "{file}: {class}");
            compared.push(command);
        }
    };
    for (page, routes) in by_page.as_object().expect("routes by page") {
        let file = format!("{}.yaml", page.trim_start_matches("docs/"));
        compare(&file, routes);
    }
    for fixture in [
        "desk-human.yaml",
        "desk-agent.yaml",
        "desk-service.yaml",
        "desk-three-seats.yaml",
    ] {
        let path = fixtures().join("simulate").join(fixture);
        let file = path.display().to_string();
        let decisions = orgspec::routes::Decisions::load(&path).expect("a design");
        let routes = serde_json::to_value(decisions.page_routes(&file).expect("the page routes"))
            .expect("the route data as JSON");
        compare(&file, &routes);
    }
    assert!(compared.len() > 20, "{} routes compared", compared.len());
    assert!(refused < compared.len(), "{refused} routes refused");

    let kinds: std::collections::BTreeSet<&str> = compared
        .iter()
        .filter_map(|reading| reading["held_by"].as_str())
        .collect();
    assert_eq!(kinds, ["agent", "human", "service"].into());
    assert!(compared.iter().any(|reading| reading["seats"] != 1));
    assert!(compared.iter().any(|reading| reading["forum_minutes"] != 0));
    assert!(
        compared
            .iter()
            .any(|reading| reading["experiment"]["reworked"] != 0)
    );
}
