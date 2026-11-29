//! Generate the OrgSpec reference pages from public YAML, or check their committed bytes.

mod decision_routes;
mod model;
mod pages;

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use pages::Files;

const OWNED_DIRS: &[&str] = &["docs/blocks", "docs/types", "docs/organizations"];

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Repository directory with the source YAML and generated pages.
    #[arg(long, default_value = ".")]
    root: PathBuf,

    /// Report missing, changed, and stale pages without writing any files.
    #[arg(long)]
    check: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("orgspec-docs: {error}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: &Cli) -> Result<bool, String> {
    let files = pages::generate(&cli.root)?;
    let obsolete = obsolete_files(&cli.root, &files)?;
    if !cli.check {
        for name in &obsolete {
            check_removable(&cli.root, name)?;
        }
    }
    let mut differences = 0;
    for (name, body) in &files {
        let path = cli.root.join(name);
        let difference = match fs::read(&path) {
            Ok(bytes) if bytes == body.as_bytes() => continue,
            Ok(_) => "changed",
            Err(error) if error.kind() == ErrorKind::NotFound => "missing",
            Err(error) => return Err(format!("{name}: {error}")),
        };
        differences += 1;
        if cli.check {
            println!("docs: {difference} {name}");
        } else {
            fs::create_dir_all(path.parent().expect("every output has a directory"))
                .and_then(|()| fs::write(&path, body))
                .map_err(|error| format!("{name}: {error}"))?;
        }
    }
    for name in obsolete {
        differences += 1;
        if cli.check {
            println!("docs: stale {name}");
        } else {
            fs::remove_file(cli.root.join(&name)).map_err(|error| format!("{name}: {error}"))?;
        }
    }

    if cli.check && differences > 0 {
        println!("docs: {differences} difference(s); run \x60task docs:generate\x60");
        return Ok(false);
    }
    if cli.check {
        println!("docs: {} generated files match", files.len());
    } else {
        println!(
            "docs: {} generated files, {differences} written or removed",
            files.len()
        );
    }
    Ok(true)
}

fn check_removable(root: &Path, name: &str) -> Result<(), String> {
    let path = root.join(name);
    let stamped = path.extension().is_some_and(|extension| extension == "md")
        && fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file())
        && fs::read_to_string(&path).is_ok_and(|body| {
            body.lines()
                .any(|line| line.starts_with(pages::STAMP) && line.ends_with(". -->"))
        });
    if stamped {
        Ok(())
    } else {
        Err(format!("stale file {name} has no orgspec-docs stamp"))
    }
}

fn obsolete_files(root: &Path, expected: &Files) -> Result<Vec<String>, String> {
    let mut directories: Vec<_> = OWNED_DIRS.iter().map(PathBuf::from).collect();
    let mut obsolete = Vec::new();
    while let Some(dir) = directories.pop() {
        let full = root.join(&dir);
        if !full.exists() {
            continue;
        }
        for entry in model::entries(&full)? {
            let path = entry
                .strip_prefix(root)
                .map_err(|error| error.to_string())?;
            let file_type = fs::symlink_metadata(&entry)
                .map_err(|error| format!("{}: {error}", path.display()))?
                .file_type();
            if file_type.is_dir() {
                directories.push(path.to_owned());
            } else {
                let name = path
                    .to_str()
                    .ok_or_else(|| format!("invalid generated filename {}", path.display()))?
                    .replace('\\', "/");
                if !expected.contains_key(&name) {
                    obsolete.push(name);
                }
            }
        }
    }
    obsolete.sort();
    Ok(obsolete)
}
