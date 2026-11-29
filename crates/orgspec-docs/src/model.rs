use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, de::DeserializeOwned};

#[derive(Deserialize)]
pub struct System {
    pub domains: Vec<String>,
}

#[derive(Deserialize)]
pub struct Domain {
    pub domain: String,
    pub summary: String,
    #[serde(default)]
    pub entities: Vec<Item>,
    #[serde(default)]
    pub types: Vec<Item>,
    #[serde(default)]
    pub commands: Vec<Item>,
    #[serde(default)]
    pub events: Vec<Item>,
    #[serde(default)]
    pub views: Vec<Item>,
    #[serde(default)]
    pub errors: Vec<Item>,
}

#[derive(Deserialize)]
pub struct Item {
    pub name: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub naming: Summary,
}

#[derive(Default, Deserialize)]
pub struct Summary {
    #[serde(default)]
    pub summary: String,
}

#[derive(Deserialize)]
pub struct Type {
    format: String,
    origin: String,
    #[serde(rename = "type")]
    pub name: String,
    pub summary: String,
    pub extends: Vec<String>,
    #[serde(default)]
    pub kinds: BTreeMap<String, Summary>,
    #[serde(default)]
    pub rules: Vec<Named>,
    #[serde(default)]
    pub defaults: Vec<Named>,
    #[serde(default)]
    pub kpis: Vec<Named>,
}

#[derive(Deserialize)]
pub struct Named {
    pub id: String,
    #[serde(default)]
    pub summary: String,
}

#[derive(Deserialize)]
pub struct Organization {
    format: String,
    origin: String,
    pub organization: String,
    pub summary: String,
    #[serde(rename = "type")]
    pub types: TypeNames,
    pub parts: BTreeMap<String, Part>,
    #[serde(default)]
    pub links: Vec<Link>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum TypeNames {
    One(String),
    Many(Vec<String>),
}

impl TypeNames {
    pub fn as_slice(&self) -> &[String] {
        match self {
            Self::One(name) => std::slice::from_ref(name),
            Self::Many(names) => names,
        }
    }
}

#[derive(Deserialize)]
pub struct Part {
    pub block: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub every: Option<serde_yaml_ng::Value>,
}

#[derive(Deserialize)]
pub struct Link {
    pub from: String,
    pub carries: String,
    pub to: String,
    #[serde(default)]
    pub scope: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
}

#[derive(Deserialize)]
pub struct Catalogue {
    pub kpis: Vec<Kpi>,
}

#[derive(Deserialize)]
pub struct Kpi {
    pub id: String,
    pub block: String,
    pub measures: String,
    pub over: String,
    pub unit: String,
    pub summary: String,
    pub how: String,
    pub direction: String,
    #[serde(default)]
    pub postures: BTreeMap<String, String>,
    pub gate: bool,
    pub reads: Vec<String>,
    pub status: String,
}

pub struct Layer {
    pub number: u32,
    pub name: String,
    pub directory: String,
    pub domains: Vec<Source<Domain>>,
}

pub struct Source<T> {
    pub slug: String,
    pub path: String,
    pub data: T,
}

pub fn yaml<T: DeserializeOwned>(root: &Path, path: &str) -> Result<T, String> {
    let text = fs::read_to_string(root.join(path)).map_err(|error| format!("{path}: {error}"))?;
    serde_yaml_ng::from_str(&text).map_err(|error| format!("{path}: {error}"))
}

pub fn entries(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let list =
        fs::read_dir(directory).map_err(|error| format!("{}: {error}", directory.display()))?;
    let mut paths = list
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("{}: {error}", directory.display()))?;
    paths.sort();
    Ok(paths)
}

fn name(value: Option<&std::ffi::OsStr>, path: &Path) -> Result<String, String> {
    value
        .and_then(|value| value.to_str())
        .filter(|value| {
            !value.is_empty()
                && value.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'-' | b'_')
                })
        })
        .map(str::to_owned)
        .ok_or_else(|| format!("invalid source name {}", path.display()))
}

pub fn sources<T: DeserializeOwned>(
    root: &Path,
    directory: &str,
) -> Result<Vec<Source<T>>, String> {
    entries(&root.join(directory))?
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "yaml")
        })
        .map(|full| {
            let slug = name(full.file_stem(), &full)?;
            if slug == "index" {
                return Err(format!("{}: source name index is reserved", full.display()));
            }
            let path = format!("{directory}/{slug}.yaml");
            let data = yaml(root, &path)?;
            Ok(Source { slug, path, data })
        })
        .collect()
}

pub fn layers(root: &Path) -> Result<Vec<Layer>, String> {
    let system: System = yaml(root, "blocks/system.yaml")?;
    let mut declared = system.domains.into_iter().collect::<BTreeSet<_>>();
    let mut layers = BTreeMap::new();
    for path in entries(&root.join("blocks"))?
        .into_iter()
        .filter(|path| path.is_dir())
    {
        if path.file_name().is_none_or(|file| file == "scenarios") {
            continue;
        }
        let directory = name(path.file_name(), &path)?;
        let (number, label) = directory
            .split_once('-')
            .and_then(|(value, label)| value.parse::<u32>().ok().map(|number| (number, label)))
            .ok_or_else(|| format!("invalid layer directory blocks/{directory}"))?;
        let domains: Vec<Source<Domain>> = sources(root, &format!("blocks/{directory}"))?;
        for domain in &domains {
            if !declared.remove(&domain.data.domain) {
                return Err(format!(
                    "{}: unexpected or repeated domain {}",
                    domain.path, domain.data.domain
                ));
            }
        }
        let layer = Layer {
            number,
            name: label.replace('-', " "),
            directory,
            domains,
        };
        if layers.insert(number, layer).is_some() {
            return Err(format!("repeated block layer {number}"));
        }
    }
    if !declared.is_empty() {
        return Err(format!(
            "missing domain source for {}",
            declared.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    Ok(layers.into_values().collect())
}

pub fn types(root: &Path) -> Result<BTreeMap<String, Source<Type>>, String> {
    let mut types = BTreeMap::new();
    for source in sources::<Type>(root, "types")? {
        if source.data.format != "orgspec-type/1" || source.data.origin != "invented" {
            return Err(format!(
                "{}: expected an invented orgspec-type/1",
                source.path
            ));
        }
        let name = source.data.name.clone();
        if types.insert(name.clone(), source).is_some() {
            return Err(format!("repeated organization type {name}"));
        }
    }
    Ok(types)
}

pub fn organizations(root: &Path) -> Result<Vec<Source<Organization>>, String> {
    let organizations = sources::<Organization>(root, "organizations")?;
    for source in &organizations {
        if source.data.format != "orgspec-organization/1" || source.data.origin != "invented" {
            return Err(format!(
                "{}: expected an invented orgspec-organization/1",
                source.path
            ));
        }
    }
    Ok(organizations)
}
