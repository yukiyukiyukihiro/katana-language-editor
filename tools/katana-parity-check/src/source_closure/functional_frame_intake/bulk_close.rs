use super::super::consumer_artifact_intake::files::{safe_file, safe_root};
use super::super::fingerprint::sha256_hex;
use super::super::operational_input::FIXED_KATANA_REVISION;
use super::CliOptions;
use super::source_binding::{SourceAnchor, build_bulk_close_anchors};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

mod candidate;
mod frames;
mod records;
pub(in crate::source_closure) use candidate::bulk_close_candidate_input;

const BINDING: &str = "bulk-close-source-binding.json";
const SCHEMA: &str = "kle.bulk-close-source-binding-diagnostic.v1";
const STAGES: [&str; 3] = ["input", "applied", "settled"];
const RECORDS: [&str; 4] = [
    "bulk-close-diagnostic.json",
    "workspace-before.json",
    "workspace-after.json",
    "workspace-effect.json",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::source_closure) enum Case {
    Others,
    All,
    Right,
    Left,
}

impl Case {
    pub(in crate::source_closure) fn parse(value: &str) -> Result<Self, String> {
        [Self::Others, Self::All, Self::Right, Self::Left]
            .into_iter()
            .find(|case| case.id() == value)
            .ok_or_else(|| format!("unknown bulk-close diagnostic case: {value}"))
    }

    pub(in crate::source_closure) fn id(self) -> &'static str {
        match self {
            Self::Others => "close-others",
            Self::All => "close-all",
            Self::Right => "close-right",
            Self::Left => "close-left",
        }
    }

    pub(in crate::source_closure) fn action(self) -> &'static str {
        match self {
            Self::Others => "CloseOtherDocuments",
            Self::All => "CloseAllDocuments",
            Self::Right => "CloseDocumentsToRight",
            Self::Left => "CloseDocumentsToLeft",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Binding {
    schema: String,
    case: String,
    diagnostic_only: bool,
    katana_revision: String,
    source: Vec<SourceAnchor>,
    artifacts: BTreeMap<String, String>,
}

pub(in crate::source_closure) fn bind(options: &CliOptions) -> Result<(), String> {
    let case = Case::parse(options.one("case")?)?;
    let verify = match options.one("operation")? {
        "emit" => false,
        "verify" => true,
        _ => return Err("bulk-close diagnostic operation must be emit or verify".into()),
    };
    let root = safe_root(Path::new(options.one("artifact-dir")?))?;
    let result = checked(&root, case, verify)?;
    if verify {
        return checked_binding_digest(&root, &result).map(|_| ());
    }
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join(BINDING))
        .map_err(|error| error.to_string())?;
    serde_json::to_writer_pretty(file, &result).map_err(|error| error.to_string())
}

fn checked_binding_digest(root: &Path, expected: &Binding) -> Result<String, String> {
    let path = safe_file(root, BINDING, "bulk-close source binding")?;
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let saved: Binding = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if saved != *expected {
        return Err("bulk-close binding differs from the fixed source or observed media".into());
    }
    Ok(sha256_hex(&bytes))
}

fn checked(root: &Path, case: Case, verify: bool) -> Result<Binding, String> {
    let artifacts = hashes(root, verify)?;
    let records = records::validate(root, case)?;
    frames::validate(root, &records)?;
    let source = build_bulk_close_anchors(case)?;
    if hashes(root, verify)? != artifacts {
        return Err("bulk-close diagnostic inputs changed during validation".into());
    }
    Ok(Binding {
        schema: SCHEMA.into(),
        case: case.id().into(),
        diagnostic_only: true,
        katana_revision: FIXED_KATANA_REVISION.into(),
        source,
        artifacts,
    })
}

fn hashes(root: &Path, verify: bool) -> Result<BTreeMap<String, String>, String> {
    let names = RECORDS
        .map(str::to_owned)
        .into_iter()
        .chain(STAGES.into_iter().flat_map(|stage| {
            ["claim", "forwarding.json", "manifest.json", "png"]
                .map(|suffix| format!("{stage}.{suffix}"))
        }));
    let mut artifacts = BTreeMap::new();
    for name in names {
        let path = safe_file(root, &name, "bulk-close diagnostic input")?;
        let bytes = fs::read(path).map_err(|error| error.to_string())?;
        if name.ends_with(".claim") && !bytes.is_empty() {
            return Err("bulk-close frame claim was not empty".into());
        }
        artifacts.insert(name, sha256_hex(&bytes));
    }
    require_exact_members(root, &artifacts, verify)?;
    Ok(artifacts)
}

fn require_exact_members(
    root: &Path,
    artifacts: &BTreeMap<String, String>,
    verify: bool,
) -> Result<(), String> {
    let mut count = 0;
    for entry in fs::read_dir(root).map_err(|error| error.to_string())? {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_| "non-UTF-8 bulk-close member")?;
        if !(artifacts.contains_key(&name) || verify && name == BINDING) {
            return Err(format!("unexpected bulk-close diagnostic member: {name}"));
        }
        count += 1;
    }
    if count != artifacts.len() + usize::from(verify) {
        return Err("bulk-close diagnostic members are incomplete".into());
    }
    Ok(())
}
