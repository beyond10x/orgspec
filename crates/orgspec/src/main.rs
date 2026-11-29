//! `orgspec check`, `orgspec change`, `orgspec type check`, `orgspec simulate` and `orgspec render`.

use clap::{Args, Parser, Subcommand};
use orgspec::assignments::Assignments;
use orgspec::check::{self, DesignReport, TypeReport, Violation, check_design_on, check_type};
use orgspec::design::{Design, Model};
use orgspec::node::{self, Node};
use orgspec::typeset::{TypePath, directory, type_dirs};
use serde::Serialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "orgspec",
    version,
    about = "Checks organization designs and organization types."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Check designs against the structural rules and the rules of their types.
    ///
    /// Exits 0 when every design is valid, 1 when a gate counts a violation or a type is
    /// refused, 2 when a document cannot be read.
    Check(CheckArgs),
    /// Print the moves from one revision of a design to the next, in an order of steps in which
    /// every design between the two passes `orgspec check` under the design's types.
    ///
    /// A step is one move, or an added or removed part with the moves that name it. The search
    /// checks at most 10000 designs. Exits 0 when an order is found, 1 when none exists or
    /// none was found within that bound (the rule that blocks is printed), 2 when a document
    /// or the file of `--accept` cannot be read, its types are refused, or the two are no
    /// revisions of one design.
    Change(ChangeArgs),
    /// Work with organization types.
    Type {
        #[command(subcommand)]
        command: TypeCommand,
    },
    /// Run the decision-queue model on designs under one load and print the KPI readings side
    /// by side: one column per design, one row per KPI.
    ///
    /// The deciding part brings its `seats` (each decides in parallel) and its `held_by`, with
    /// the default behaviour profile of that holder kind: human 100 % of the handling time, 50
    /// wrong decisions in 1000, 8 h from 09:00; agent 25 %, 100 in 1000, 24 h; mixed 50 %, 20
    /// in 1000, 12 h from 07:00; service 10 %, 10 in 1000, 24 h. A wrong decision is handled
    /// again and counted as reworked.
    ///
    /// Then work items arrive at each process and take its steps, each at a position that plays
    /// the step's role, with the profile of its holders; a second table reads throughput,
    /// backlog, lead time and escalation rate of each design, unit and role.
    ///
    /// Exits 0 with the tables, 2 when a design cannot be read, has no route to run, its decider
    /// or a position of a step has a holder kind without a profile or seats out of range, or the
    /// load is out of range.
    Simulate(SimulateArgs),
    /// Draw designs into a static site in `--out`: one page per design with its parts and
    /// links as a graph, the findings of the check marked on the parts they name, and the KPI
    /// catalogue of its types.
    ///
    /// Positions held by agents, by humans and agents, and by a service are coloured apart
    /// from those held by humans. With `--transition` one page per step of the change, with the
    /// moves of the step highlighted and a slider over the steps; with `--simulate` the readings
    /// of `orgspec simulate` side by side. The pages load nothing from elsewhere and hold no
    /// path of the machine; the command writes the files and publishes nothing. The same inputs
    /// on the same `--today` give the same bytes.
    ///
    /// Exits 0 when the site is written, whatever the check finds; 2 when an input cannot be
    /// read, the change does not fit the first design, or the site cannot be written.
    Render(RenderArgs),
}

#[derive(Args)]
struct RenderArgs {
    /// A directory of type documents. Read as well: each entry of ORGSPEC_TYPE_PATH, ./types,
    /// and for each design the directory `types` beside the design's directory.
    #[arg(long = "type-path", value_name = "DIR")]
    type_path: Vec<PathBuf>,
    /// An assignments document (orgspec-assignments/1), read for the design of its
    /// organization; a document for none of the designs is refused. The site shows the number
    /// of holders of a position, never a holder.
    #[arg(long, value_name = "FILE")]
    assignments: Vec<PathBuf>,
    /// What `orgspec change --json` printed for a change of the first design: one page per
    /// step, `step-0.html` the first design.
    #[arg(long, value_name = "FILE")]
    transition: Option<PathBuf>,
    /// Run `orgspec simulate` on the designs with its default load and add its readings.
    #[arg(long)]
    simulate: bool,
    /// The day the exceptions are read on, as for `orgspec check`.
    #[arg(long, value_name = "DATE", value_parser = day)]
    today: Option<String>,
    /// The directory the site is written to; made when missing. A page an earlier render left
    /// there (index.html, simulate.html, design-*.html, step-*.html) is removed; other files stay.
    #[arg(long, value_name = "DIR")]
    out: PathBuf,
    #[arg(required = true, value_name = "DESIGN")]
    files: Vec<PathBuf>,
}

fn render(args: &RenderArgs) -> Result<usize, String> {
    let input = orgspec::render::Input {
        designs: args.files.clone(),
        type_path: args.type_path.clone(),
        env_type_path: std::env::var("ORGSPEC_TYPE_PATH").ok(),
        assignments: args.assignments.clone(),
        transition: args.transition.clone(),
        simulate: args.simulate,
        today: args.today.clone().unwrap_or_else(check::today),
    };
    let site = orgspec::render::render(&input)?;
    orgspec::render::write(&site, &args.out)?;
    Ok(site.len())
}

#[derive(Args)]
struct SimulateArgs {
    /// Run the route of this decision class. Given more than once, each design runs the first
    /// class it has a route for. Without it, each design runs the route its example page opens
    /// with: a direct one, else the forum with the shortest interval.
    #[arg(long = "decision", value_name = "CLASS")]
    decisions: Vec<String>,
    /// Requests that arrive each day, 1 to 100 [default: 12].
    #[arg(long, value_name = "N")]
    requests_per_day: Option<u32>,
    /// Minutes a human decider handles one request, 1 to 480 [default: 90]. Other holder kinds
    /// take their profile's share of it.
    #[arg(long, value_name = "N")]
    handling_minutes: Option<u32>,
    /// Days to run, 1 to 90 [default: the longest meeting interval of the routes plus a week,
    /// 14 to 90].
    #[arg(long, value_name = "N")]
    days: Option<u32>,
    /// The seed of the arrivals, 0 to 1000000 [default: 42]. One seed gives the same output.
    #[arg(long, value_name = "N")]
    seed: Option<u32>,
    /// Work items that arrive each day at each process, 0 to 100 [default: 24]. Zero runs no
    /// work.
    #[arg(long, value_name = "N")]
    items_per_day: Option<u32>,
    /// Minutes a human takes for one step of a process, 1 to 480 [default: 30]. Other holder
    /// kinds take their profile's share of it; a `wait` step lasts this long.
    #[arg(long, value_name = "N")]
    step_minutes: Option<u32>,
    /// Print one JSON object: the load, one reading per design and the work load.
    #[arg(long)]
    json: bool,
    #[arg(required = true, value_name = "DESIGN")]
    files: Vec<PathBuf>,
}

fn simulate(args: &SimulateArgs) -> Result<String, String> {
    let designs = args
        .files
        .iter()
        .map(|file| orgspec::simulate::Design::load(file))
        .collect::<Result<Vec<_>, _>>()?;
    let routes = orgspec::simulate::routes_of(&designs);
    let load = orgspec::simulate::Load {
        requests_per_day: args.requests_per_day,
        handling_minutes: args.handling_minutes,
        days: args.days,
        seed: args.seed,
        items_per_day: args.items_per_day,
        step_minutes: args.step_minutes,
    };
    let comparison = orgspec::simulate::compare(&designs, &routes, &args.decisions, load)?;
    Ok(if args.json {
        serde_json::to_string_pretty(&comparison).map_err(|error| error.to_string())?
    } else {
        comparison.lines().join("\n")
    })
}

#[derive(Subcommand)]
enum TypeCommand {
    /// Check types against the types they extend.
    ///
    /// Exits 0 when every type is accepted, 1 when one is refused, 2 when a document cannot be
    /// read.
    Check(Files),
}

#[derive(Args)]
struct CheckArgs {
    /// An assignments document (orgspec-assignments/1): who holds which position. A design is
    /// read with the document that names its organization. Without one, `holders` rules are not
    /// read.
    #[arg(long, value_name = "FILE")]
    assignments: Vec<PathBuf>,
    /// The day the exceptions of a design are read on, YYYY-MM-DD [default: today by the system
    /// clock, in UTC]. An exception holds through the day it expires.
    #[arg(long, value_name = "DATE", value_parser = day)]
    today: Option<String>,
    #[command(flatten)]
    files: Files,
}

#[derive(Args)]
struct Files {
    /// A directory of type documents. Read as well: each entry of ORGSPEC_TYPE_PATH, ./types,
    /// for a design the directory `types` beside the design's directory, and for a type the
    /// directory of its file.
    #[arg(long = "type-path", value_name = "DIR")]
    type_path: Vec<PathBuf>,
    /// Print one JSON array with one object per file.
    #[arg(long)]
    json: bool,
    #[arg(required = true, value_name = "FILE")]
    files: Vec<PathBuf>,
}

#[derive(Args)]
struct ChangeArgs {
    /// A directory of type documents. Read as well: each entry of ORGSPEC_TYPE_PATH, ./types,
    /// and the directory `types` beside the first design's directory.
    #[arg(long = "type-path", value_name = "DIR")]
    type_path: Vec<PathBuf>,
    /// The day the exceptions of the designs are read on, as for `orgspec check`.
    #[arg(long, value_name = "DATE", value_parser = day)]
    today: Option<String>,
    /// Print one JSON object: the moves, the steps or the rules that block.
    #[arg(long)]
    json: bool,
    /// A file of accepted violations: what `orgspec check --json` prints for the first design.
    /// A violation is matched by its rule and subject. The designs may break the accepted
    /// violations the first design breaks; a step adds none beyond them, and one a step took
    /// away does not come back.
    #[arg(long, value_name = "FILE")]
    accept: Option<PathBuf>,
    /// The revision the change starts from.
    #[arg(value_name = "FROM")]
    from: PathBuf,
    /// The revision the change ends at.
    #[arg(value_name = "TO")]
    to: PathBuf,
}

/// `orgspec change`: reads both designs and their types, derives the moves and searches an
/// order of them.
fn change(args: &ChangeArgs) -> Result<ExitCode, String> {
    let read =
        |file: &Path| node::load(file).map_err(|error| format!("{}: {error}", file.display()));
    let (from, to) = (read(&args.from)?, read(&args.to)?);
    let moves = orgspec::change::diff(&from, &to)?;
    let design = Design::read(&from)?;
    let env = std::env::var("ORGSPEC_TYPE_PATH").ok();
    let beside = directory(&args.from).join("..").join("types");
    let dirs = type_dirs(
        &args.type_path,
        env.as_deref(),
        Path::new(""),
        Some(&beside),
    );
    let named_by = format!("the design `{}`", design.organization);
    let resolution = TypePath::scan(&dirs)?.resolve(&design.types, &named_by)?;
    if let Some(r) = resolution.refusals.first() {
        return Err(format!(
            "the types of the design are refused: {} {} {}",
            r.refusal, r.subject, r.message
        ));
    }
    let set = &resolution.set;
    let today = args.today.clone().unwrap_or_else(check::today);
    let gated = |doc: &Node| -> Vec<Violation> {
        match Design::read(doc) {
            Ok(design) => {
                let mut model = Model::new(&design, set);
                let (_, found) = check::violations(&mut model);
                let (kept, _) = check::except(&model, found, &today);
                kept.into_iter().filter(|v| v.gate).collect()
            }
            Err(message) => vec![Violation {
                rule: "unreadable".to_string(),
                gate: true,
                subject: design.organization.clone(),
                message,
            }],
        }
    };
    let accepted = match &args.accept {
        None => None,
        Some(file) => {
            let text = std::fs::read_to_string(file)
                .map_err(|error| format!("{}: {error}", file.display()))?;
            Some(
                orgspec::change::accepted(&text, &design.organization)
                    .map_err(|error| format!("{}: {error}", file.display()))?,
            )
        }
    };
    let plan = orgspec::change::plan_accepting(
        &from,
        &to,
        &moves,
        orgspec::change::MAX_CHECKS,
        &accepted.clone().unwrap_or_default(),
        gated,
    );
    let count = accepted.as_ref().map(std::collections::BTreeSet::len);
    let (from_name, to_name) = (
        args.from.display().to_string(),
        args.to.display().to_string(),
    );
    if args.json {
        let report = orgspec::change::report(
            &plan,
            &moves,
            &from_name,
            &to_name,
            &resolution.set.names(),
            count,
        );
        println!(
            "{}",
            serde_json::to_string_pretty(&report).unwrap_or_default()
        );
    } else {
        let head = format!(
            "orgspec change: {from_name} -> {to_name}: type {}",
            design.types.join("+")
        );
        for line in orgspec::change::lines(&plan, &moves, &head, count) {
            println!("{line}");
        }
    }
    Ok(ExitCode::from(plan.exit_code()))
}

/// Reads the value of `--today`.
fn day(text: &str) -> Result<String, String> {
    if check::is_day(text) {
        Ok(text.to_string())
    } else {
        Err("expected a date such as 2026-12-31".to_string())
    }
}

/// What one file came to: its exit code, its lines and its JSON object.
struct Outcome {
    code: u8,
    lines: Vec<String>,
    json: Value,
}

fn outcome<R: Serialize>(
    file: &Path,
    result: Result<R, String>,
    code: fn(&R) -> u8,
    lines: fn(&R) -> Vec<String>,
) -> Outcome {
    match result {
        Ok(report) => Outcome {
            code: code(&report),
            lines: lines(&report),
            json: serde_json::to_value(&report).unwrap_or_default(),
        },
        Err(error) => {
            let name = file.display().to_string();
            eprintln!("orgspec: {name}: {error}");
            Outcome {
                code: 2,
                lines: Vec::new(),
                json: json!({ "file": name, "valid": false, "error": error }),
            }
        }
    }
}

/// Checks every file with the type path of that file and prints the outcomes. `beside` names
/// the directory a file adds to the type path.
fn run(
    files: &Files,
    beside: impl Fn(&Path) -> PathBuf,
    check: impl Fn(&Path, &[PathBuf]) -> Outcome,
) -> ExitCode {
    let env = std::env::var("ORGSPEC_TYPE_PATH").ok();
    let outcomes: Vec<Outcome> = files
        .files
        .iter()
        .map(|file| {
            let beside = beside(file);
            let dirs = type_dirs(
                &files.type_path,
                env.as_deref(),
                Path::new(""),
                Some(&beside),
            );
            check(file, &dirs)
        })
        .collect();
    if files.json {
        let all: Vec<&Value> = outcomes.iter().map(|o| &o.json).collect();
        println!("{}", serde_json::to_string_pretty(&all).unwrap_or_default());
    } else {
        for line in outcomes.iter().flat_map(|o| &o.lines) {
            println!("{line}");
        }
    }
    ExitCode::from(outcomes.iter().map(|o| o.code).max().unwrap_or(0))
}

/// The assignments document that names the organization of the design in `file`; the only one
/// given when none names it, so that the check refuses it by name.
fn assignments_for<'a>(file: &Path, read: &'a [Assignments]) -> Option<&'a Assignments> {
    let organization = node::load(file).ok().and_then(|doc| {
        doc.get("organization")
            .and_then(Node::as_str)
            .map(str::to_string)
    });
    read.iter()
        .find(|doc| Some(&doc.organization) == organization.as_ref())
        .or(match read {
            [only] => Some(only),
            _ => None,
        })
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Command::Check(args) => {
            let today = args.today.clone().unwrap_or_else(check::today);
            let mut read = Vec::new();
            for file in &args.assignments {
                match Assignments::load(file) {
                    Ok(doc) => read.push(doc),
                    Err(error) => {
                        eprintln!("orgspec: {error}");
                        return ExitCode::from(2);
                    }
                }
            }
            run(
                &args.files,
                |file| directory(file).join("..").join("types"),
                |file, dirs| {
                    let result = check_design_on(file, dirs, assignments_for(file, &read), &today);
                    outcome(file, result, DesignReport::exit_code, DesignReport::lines)
                },
            )
        }
        Command::Change(args) => change(&args).unwrap_or_else(|error| {
            eprintln!("orgspec: {error}");
            ExitCode::from(2)
        }),
        Command::Type {
            command: TypeCommand::Check(files),
        } => run(&files, directory, |file, dirs| {
            let result = check_type(file, dirs);
            outcome(file, result, TypeReport::exit_code, TypeReport::lines)
        }),
        Command::Simulate(args) => match simulate(&args) {
            Ok(output) => {
                println!("{output}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("orgspec simulate: {error}");
                ExitCode::from(2)
            }
        },
        Command::Render(args) => match render(&args) {
            Ok(files) => {
                println!(
                    "orgspec render: {} design(s), {files} file(s) in {}",
                    args.files.len(),
                    args.out.display()
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("orgspec render: {error}");
                ExitCode::from(2)
            }
        },
    }
}
