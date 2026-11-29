//! `orgspec check` and `orgspec type check`.

use clap::{Args, Parser, Subcommand};
use orgspec::assignments::Assignments;
use orgspec::check::{DesignReport, TypeReport, check_design_with, check_type};
use orgspec::node::{self, Node};
use orgspec::typeset::{directory, type_dirs};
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
    /// Work with organization types.
    Type {
        #[command(subcommand)]
        command: TypeCommand,
    },
    /// Run the decision-queue model on designs under one load and print the KPI readings side
    /// by side: one column per design, one row per KPI.
    ///
    /// Exits 0 with the table, 2 when a design cannot be read, has no route to run or the load
    /// is out of range.
    Simulate(SimulateArgs),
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
    /// Minutes the decider handles one request, 1 to 480 [default: 90].
    #[arg(long, value_name = "N")]
    handling_minutes: Option<u32>,
    /// Days to run, 1 to 90 [default: the longest meeting interval of the routes plus a week,
    /// 14 to 90].
    #[arg(long, value_name = "N")]
    days: Option<u32>,
    /// The seed of the arrivals, 0 to 1000000 [default: 42]. One seed gives the same output.
    #[arg(long, value_name = "N")]
    seed: Option<u32>,
    /// Print one JSON object: the load and one reading per design.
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
                    let result = check_design_with(file, dirs, assignments_for(file, &read));
                    outcome(file, result, DesignReport::exit_code, DesignReport::lines)
                },
            )
        }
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
    }
}
