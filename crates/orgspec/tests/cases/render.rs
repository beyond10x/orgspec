//! `orgspec render`: any design drawn into a self-contained static site.

use super::common::fixtures;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A fresh directory under the test target's scratch directory.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("render")
        .join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("the old scratch directory is removed");
    }
    std::fs::create_dir_all(&dir).expect("the scratch directory is made");
    dir
}

/// Runs `orgspec` in `dir` without a type path in the environment.
fn orgspec_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_orgspec"))
        .current_dir(dir)
        .env_remove("ORGSPEC_TYPE_PATH")
        .args(args)
        .output()
        .expect("orgspec runs")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Every file under `dir`, by its path relative to `dir`, with its bytes.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).expect("the site directory is read") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let name = path
                    .strip_prefix(base)
                    .expect("under the site")
                    .to_string_lossy()
                    .into_owned();
                out.insert(name, std::fs::read(&path).expect("a file is read"));
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(dir, dir, &mut out);
    out
}

fn page(site: &BTreeMap<String, Vec<u8>>, name: &str) -> String {
    let bytes = site
        .get(name)
        .unwrap_or_else(|| panic!("no page {name}; pages: {:?}", site.keys()));
    String::from_utf8(bytes.clone()).expect("UTF-8")
}

/// Renders into a fresh directory `name` and returns the files written.
fn render(name: &str, cwd: &Path, args: &[&str]) -> (PathBuf, BTreeMap<String, Vec<u8>>) {
    let out = scratch(name).join("site");
    let site = render_into(&out, cwd, args);
    (out, site)
}

/// Renders into `out`, which may hold files already, and returns every file under it.
fn render_into(out: &Path, cwd: &Path, args: &[&str]) -> BTreeMap<String, Vec<u8>> {
    let out = out.to_path_buf();
    let out_text = out.display().to_string();
    let mut all = vec!["render"];
    all.extend_from_slice(args);
    all.extend_from_slice(&["--out", &out_text]);
    let run = orgspec_in(cwd, &all);
    assert_eq!(run.status.code(), Some(0), "{}", stderr(&run));
    let site = files(&out);
    offline(&site, &[&root(), &out, cwd]);
    site
}

/// No file names a URL of another host, loads anything from outside the site or holds a path of
/// the machine it was rendered on.
fn offline(site: &BTreeMap<String, Vec<u8>>, paths: &[&Path]) {
    assert!(!site.is_empty(), "the site has files");
    for (name, bytes) in site {
        let text = String::from_utf8_lossy(bytes);
        for needle in [
            "http://", "https://", "//cdn", "@import", " src=", "<link", "url(",
        ] {
            assert!(!text.contains(needle), "{name} holds `{needle}`");
        }
        for path in paths {
            let real = std::fs::canonicalize(path).expect("a real path");
            for shown in [path.display().to_string(), real.display().to_string()] {
                assert!(!text.contains(&shown), "{name} holds the path {shown}");
            }
        }
    }
}

/// The value of attribute `attr` of the element that carries `marker`, such as
/// `data-part="builder"`.
fn attr_of(html: &str, marker: &str, attr: &str) -> String {
    let at = html
        .find(marker)
        .unwrap_or_else(|| panic!("no element with {marker}"));
    let start = html[..at].rfind('<').expect("an element");
    let end = at + html[at..].find('>').expect("the end of the tag");
    let tag = &html[start..end];
    let key = format!(" {attr}=\"");
    let from = tag
        .find(&key)
        .unwrap_or_else(|| panic!("{marker} has no {attr}: {tag}"))
        + key.len();
    let len = tag[from..].find('"').expect("a closing quote");
    tag[from..from + len].to_string()
}

fn classes(html: &str, marker: &str) -> Vec<String> {
    attr_of(html, marker, "class")
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

fn has_class(html: &str, marker: &str, class: &str) -> bool {
    classes(html, marker).iter().any(|c| c == class)
}

#[test]
fn render_draws_each_example_design_with_its_holders_coloured_apart() {
    let (_, site) = render(
        "examples",
        &root(),
        &[
            "organizations/agent-shop.yaml",
            "organizations/clinic.yaml",
            "--type-path",
            "types",
            "--today",
            "2026-12-01",
        ],
    );
    let index = page(&site, "index.html");
    assert!(
        index.contains("href=\"design-1-agent-shop.html\""),
        "{index}"
    );
    assert!(index.contains("href=\"design-2-clinic.html\""), "{index}");
    let shop = page(&site, "design-1-agent-shop.html");
    assert!(shop.contains("<svg"), "the design is drawn");
    for (part, class) in [
        ("builder", "held-agent"),
        ("answerer", "held-mixed"),
        ("product_lead", "held-human"),
    ] {
        let marker = format!("data-part=\"{part}\"");
        assert!(
            has_class(&shop, &marker, class),
            "{part}: {:?}",
            classes(&shop, &marker)
        );
    }
    assert!(has_class(&shop, "data-part=\"planner_squad\"", "unit"));
    let link = "data-link=\"builder->build_steward:reports_to\"";
    assert!(has_class(&shop, link, "link"), "{:?}", classes(&shop, link));
    for kpi in ["releases_per_week", "agent_held_seat_share"] {
        assert!(
            shop.contains(&format!("id=\"kpi-{kpi}\"")),
            "the KPI catalogue of the types lists {kpi}"
        );
    }
    let clinic = page(&site, "design-2-clinic.html");
    assert!(clinic.contains("data-part=\"nurse\""));
}

const HARBOUR: &str = "format: orgspec-organization/1
organization: harbour
type: kept
origin: invented
summary: A small harbour office kept outside the repository layout.
parts:
  harbour:    { block: organization, form: company }
  board:      { block: unit, nature: governing, in: harbour }
  desk:       { block: unit, nature: line, basis: function, in: harbour }
  clerk_role: { block: role, purpose: \"Books berths.\" }
  head:       { block: position, in: desk, role: clerk_role }
  booker:     { block: position, in: desk, role: clerk_role, held_by: agent }
  pair:       { block: position, in: desk, role: clerk_role, held_by: mixed, seats: 2 }
  gate:       { block: position, in: desk, role: clerk_role, held_by: service }
  berths:     { block: decision_class }
  removal:    { block: decision_class, reversible: false }
  weekly:     { block: forum, convenes: desk, every: 4w }
links:
  - { from: head, to: board, carries: reports_to }
  - { from: booker, to: head, carries: reports_to }
  - { from: booker, to: head, carries: answers_to }
  - { from: pair, to: head, carries: reports_to }
  - { from: pair, to: head, carries: answers_to }
  - { from: gate, to: head, carries: reports_to }
  - { from: head, to: berths, carries: decides }
  - { from: booker, to: removal, carries: decides }
  - { from: head, to: weekly, carries: accountable }
exceptions:
  - rule: agent_decides_only_reversible
    subject: \"booker->removal:decides\"
    reason: The agent clears the berth list until a second clerk is seated.
    expires: 2026-12-31
  - rule: forum_meets_weekly
    subject: weekly
    reason: The forum meets monthly over the winter.
    expires: 2026-06-30
";

const KEPT: &str = "format: orgspec-type/1
type: kept
origin: invented
summary: An office in which agents decide only what can be undone and forums meet every week.
rules:
  - id: agent_decides_only_reversible
    summary: A position held by agents decides no irreversible decision class.
    rule: forbid
    carries: decides
    from: { block: position, held_by: agent }
    to: { block: decision_class, where: { reversible: false } }
  - id: forum_meets_weekly
    summary: Every forum meets at least every week.
    rule: value
    each: { block: forum }
    field: every
    max: 1w
kpis:
  - id: berths_booked_per_day
    block: unit
    measures: quality
    unit: count
    summary: Berths booked per day by a unit.
    direction: higher
";

/// A design and its type in two directories of their own, neither named `types`.
fn harbour(name: &str) -> PathBuf {
    let dir = scratch(name);
    std::fs::create_dir_all(dir.join("designs")).expect("a design directory");
    std::fs::create_dir_all(dir.join("kinds")).expect("a type directory");
    std::fs::write(dir.join("designs/harbour.yaml"), HARBOUR).expect("the design is written");
    std::fs::write(dir.join("kinds/kept.yaml"), KEPT).expect("the type is written");
    dir
}

#[test]
fn render_draws_a_design_kept_outside_the_repository_layout_and_marks_its_findings() {
    let dir = harbour("outside");
    let check = orgspec_in(
        &dir,
        &["type", "check", "--type-path", "kinds", "kinds/kept.yaml"],
    );
    assert_eq!(check.status.code(), Some(0), "{}", stderr(&check));
    let (_, site) = render(
        "outside-site",
        &dir,
        &[
            "designs/harbour.yaml",
            "--type-path",
            "kinds",
            "--today",
            "2026-12-01",
        ],
    );
    let html = page(&site, "design-1-harbour.html");
    for (part, class) in [
        ("booker", "held-agent"),
        ("pair", "held-mixed"),
        ("gate", "held-service"),
        ("head", "held-human"),
    ] {
        let marker = format!("data-part=\"{part}\"");
        assert!(
            has_class(&html, &marker, class),
            "{part}: {:?}",
            classes(&html, &marker)
        );
    }
    let weekly = "data-part=\"weekly\"";
    assert!(
        has_class(&html, weekly, "finding"),
        "{:?}",
        classes(&html, weekly)
    );
    let excepted = "data-link=\"booker->removal:decides\"";
    assert!(
        has_class(&html, excepted, "excepted"),
        "{:?}",
        classes(&html, excepted)
    );
    assert!(!has_class(&html, excepted, "finding"));
    assert!(!has_class(&html, "data-part=\"berths\"", "finding"));
    assert!(html.contains("forum_meets_weekly"), "the finding is listed");
    assert!(html.contains("until 2026-12-31"), "the exception is listed");
    assert!(html.contains("id=\"kpi-berths_booked_per_day\""));

    let (_, later) = render(
        "outside-later",
        &dir,
        &[
            "designs/harbour.yaml",
            "--type-path",
            "kinds",
            "--today",
            "2027-01-05",
        ],
    );
    let html = page(&later, "design-1-harbour.html");
    assert!(
        has_class(&html, excepted, "finding"),
        "an expired exception marks nothing as excepted: {:?}",
        classes(&html, excepted)
    );
}

#[test]
fn render_draws_one_page_per_step_of_a_transition_with_a_slider() {
    let dir = scratch("transition");
    let from = fixtures().join("change/ordered/from.yaml");
    let to = fixtures().join("change/ordered/to.yaml");
    let change = orgspec_in(
        &dir,
        &[
            "change",
            "--json",
            &from.display().to_string(),
            &to.display().to_string(),
        ],
    );
    assert_eq!(change.status.code(), Some(0), "{}", stderr(&change));
    std::fs::write(dir.join("change.json"), &change.stdout).expect("the change is written");
    let report: Value = serde_json::from_slice(&change.stdout).expect("JSON");
    let steps: Vec<Vec<usize>> = report["steps"]
        .as_array()
        .expect("steps")
        .iter()
        .map(|step| {
            step.as_array()
                .expect("a step")
                .iter()
                .map(|n| n.as_u64().expect("a number") as usize)
                .collect()
        })
        .collect();
    assert!(steps.len() > 2, "{steps:?}");
    let moves = report["moves"].as_array().expect("moves");

    std::fs::copy(&from, dir.join("from.yaml")).expect("the design is copied");
    let (_, site) = render(
        "transition-site",
        &dir,
        &[
            "from.yaml",
            "--transition",
            "change.json",
            "--today",
            "2026-12-01",
        ],
    );
    let index = page(&site, "index.html");
    assert!(index.contains("href=\"step-0.html\""), "{index}");
    for k in 0..=steps.len() {
        let html = page(&site, &format!("step-{k}.html"));
        let slider = format!(
            "<input type=\"range\" id=\"step\" min=\"0\" max=\"{}\" value=\"{k}\"",
            steps.len()
        );
        assert!(html.contains(&slider), "step {k} has the slider: {slider}");
        assert!(
            html.contains("<script>"),
            "the slider moves between the pages"
        );
        if k == 0 {
            continue;
        }
        for &number in &steps[k - 1] {
            let moved = &moves[number - 1];
            let marker = format!("data-move=\"{number}\"");
            assert!(
                has_class(&html, &marker, "moved"),
                "step {k}, move {number} is highlighted in the list"
            );
            if let Some(part) = moved["part"].as_str() {
                let marker = format!("data-part=\"{part}\"");
                assert!(
                    has_class(&html, &marker, "moved"),
                    "step {k}, move {number}: {part} is highlighted in the graph: {:?}",
                    classes(&html, &marker)
                );
            }
        }
        let others: Vec<usize> = steps
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != k - 1)
            .flat_map(|(_, step)| step.clone())
            .collect();
        for number in others {
            let marker = format!("data-move=\"{number}\"");
            if html.contains(&marker) {
                assert!(
                    !has_class(&html, &marker, "moved"),
                    "step {k}, move {number}"
                );
            }
        }
    }
    let last = page(&site, &format!("step-{}.html", steps.len()));
    assert!(has_class(&last, "data-part=\"barista\"", "held-mixed"));
    let first = page(&site, "step-0.html");
    assert!(has_class(&first, "data-part=\"barista\"", "held-human"));
}

#[test]
fn render_with_simulate_puts_the_readings_of_the_designs_side_by_side() {
    let (_, site) = render(
        "simulate",
        &root(),
        &[
            "organizations/clinic.yaml",
            "organizations/studio.yaml",
            "--type-path",
            "types",
            "--today",
            "2026-12-01",
            "--simulate",
        ],
    );
    let index = page(&site, "index.html");
    assert!(index.contains("href=\"simulate.html\""));
    let html = page(&site, "simulate.html");
    for row in [
        "decision_latency_seconds",
        "mean_wait_minutes",
        "throughput_per_day",
        "lead_time_median_minutes",
        "escalation_rate",
    ] {
        assert!(
            html.contains(&format!("<th scope=\"row\">{row}</th>")),
            "row {row}"
        );
    }
    for design in ["clinic", "studio"] {
        assert!(
            html.contains(&format!("<th scope=\"col\">{design}</th>")),
            "a column for {design}"
        );
    }
}

#[test]
fn render_gives_the_same_bytes_for_the_same_inputs() {
    let dir = harbour("twice");
    let args = [
        "designs/harbour.yaml",
        "--type-path",
        "kinds",
        "--today",
        "2026-12-01",
    ];
    let (_, first) = render("twice-1", &dir, &args);
    let (_, second) = render("twice-2", &dir, &args);
    assert_eq!(
        first.keys().collect::<Vec<_>>(),
        second.keys().collect::<Vec<_>>()
    );
    assert!(first == second, "the two sites differ");
}

#[test]
fn render_refuses_a_design_it_cannot_read_with_exit_2() {
    let dir = scratch("unreadable");
    std::fs::write(dir.join("bad.yaml"), "format: orgspec-organization/1\n").expect("written");
    let out = orgspec_in(&dir, &["render", "bad.yaml", "--out", "site"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("bad.yaml"), "{}", stderr(&out));
    assert!(!dir.join("site").exists(), "nothing is written");
}

/// A part of a directory name that nothing in a site may hold.
const MARKER: &str = "marker-q7z3k9";

const PIER: &str = "format: orgspec-organization/1
organization: pier
type: [twice, missing]
origin: invented
summary: A pier whose types are refused.
parts:
  pier: { block: organization, form: company }
";

const TWICE: &str = "format: orgspec-type/1
type: twice
origin: invented
summary: A type declared in two files.
";

const HARBOUR_HOLDERS: &str = "format: orgspec-assignments/1
organization: harbour
origin: invented
assignments:
  - { position: head, holder: h1 }
";

#[test]
fn render_writes_no_path_given_on_the_command_line_into_any_file() {
    let dir = scratch(&format!("{MARKER}-paths"));
    let write = |path: &str, text: &str| {
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().expect("a directory")).expect("a directory");
        std::fs::write(file, text).expect("written");
    };
    write("designs/harbour.yaml", HARBOUR);
    write(
        "designs/harbour-next.yaml",
        &HARBOUR.replace("held_by: mixed, seats: 2", "held_by: mixed, seats: 3"),
    );
    write("designs/pier.yaml", PIER);
    write("kinds/kept.yaml", KEPT);
    write("kinds/twice-a.yaml", TWICE);
    write("kinds/twice-b.yaml", TWICE);
    write("kinds/broken.yaml", "format: [\n");
    write("assign.yaml", HARBOUR_HOLDERS);
    let abs = |path: &str| dir.join(path).display().to_string();
    let elsewhere = scratch("paths-cwd");
    let change = orgspec_in(
        &elsewhere,
        &[
            "change",
            "--json",
            "--type-path",
            &abs("kinds"),
            "--today",
            "2026-12-01",
            &abs("designs/harbour.yaml"),
            &abs("designs/harbour-next.yaml"),
        ],
    );
    assert!(
        String::from_utf8_lossy(&change.stdout).contains(MARKER),
        "the change names its designs by path: {}",
        stderr(&change)
    );
    write("change.json", &String::from_utf8_lossy(&change.stdout));

    let (_, site) = render(
        "paths-site",
        &elsewhere,
        &[
            &abs("designs/harbour.yaml"),
            &abs("designs/pier.yaml"),
            "--type-path",
            &abs("kinds"),
            "--assignments",
            &abs("assign.yaml"),
            "--transition",
            &abs("change.json"),
            "--today",
            "2026-12-01",
        ],
    );
    assert!(site.contains_key("step-0.html"));
    let pier = page(&site, "design-2-pier.html");
    assert!(
        pier.contains("type_declared_twice"),
        "the refusal is listed"
    );
    assert!(
        pier.contains("twice-a.yaml") && pier.contains("broken.yaml"),
        "a type file is named by its file name"
    );
    for (name, bytes) in &site {
        let text = String::from_utf8_lossy(bytes);
        assert!(
            !text.contains(MARKER),
            "{name} holds a path given on the command line"
        );
    }
}

#[test]
fn render_removes_the_pages_of_an_earlier_render_and_keeps_every_other_file() {
    let dir = scratch("stale");
    let from = fixtures().join("change/ordered/from.yaml");
    let text = std::fs::read_to_string(&from).expect("the design");
    std::fs::write(dir.join("from.yaml"), &text).expect("written");
    std::fs::write(dir.join("again.yaml"), &text).expect("written");
    std::fs::write(
        dir.join("one.yaml"),
        text.replace("barista_role, seats: 2", "barista_role, seats: 3"),
    )
    .expect("written");
    let change = |to: &str, json: &str| {
        let out = orgspec_in(&dir, &["change", "--json", "from.yaml", to]);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
        std::fs::write(dir.join(json), &out.stdout).expect("written");
    };
    change(
        &fixtures()
            .join("change/ordered/to.yaml")
            .display()
            .to_string(),
        "many.json",
    );
    change("one.yaml", "one.json");

    let out = dir.join("site");
    std::fs::create_dir_all(&out).expect("the site directory");
    std::fs::write(out.join("keep.txt"), "kept").expect("written");
    std::fs::write(out.join("about.html"), "<p>kept</p>").expect("written");
    let args = |json: &'static str, designs: &[&'static str]| {
        let mut args: Vec<&str> = designs.to_vec();
        args.extend_from_slice(&["--transition", json, "--today", "2026-12-01"]);
        args
    };
    let first = render_into(&out, &dir, &args("many.json", &["from.yaml", "again.yaml"]));
    assert!(first.contains_key("step-3.html") && first.contains_key("design-2-again.html"));
    let second = render_into(&out, &dir, &args("one.json", &["from.yaml"]));
    let names: Vec<&String> = second.keys().collect();
    assert_eq!(
        names,
        [
            "about.html",
            "design-1-from.html",
            "index.html",
            "keep.txt",
            "step-0.html",
            "step-1.html"
        ],
        "only the pages of the last render and the foreign files"
    );
    assert_eq!(second["keep.txt"], b"kept");
    assert_eq!(second["about.html"], b"<p>kept</p>");
}
