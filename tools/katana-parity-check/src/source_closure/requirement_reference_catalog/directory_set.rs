use serde::Deserialize;

use super::super::{
    model::{FileIdentity, Occurrence, SelectionOutcome, SemanticUnresolved},
    sources::SourceIndex,
};
use crate::source_closure::{
    fixed_reference::SdkSourceRoot, operational_input::FIXED_KATANA_REVISION,
};

const INVENTORY: &str = include_str!("../../../../../docs/v0-1-0-fixed-source-directories.json");

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Inventory {
    fixed_revision: String,
    directories: Vec<Directory>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Directory {
    path: String,
    files: Vec<FileIdentity>,
}

fn inventory() -> Result<Vec<Directory>, String> {
    let parsed: Inventory = serde_json::from_str(INVENTORY).map_err(|error| error.to_string())?;
    if parsed.fixed_revision != FIXED_KATANA_REVISION {
        return Err("directory inventory revision differs from the fixed source".into());
    }
    Ok(parsed.directories)
}

pub(in crate::source_closure::requirement_reference_catalog) fn verify_sdk(
    sdk: &SdkSourceRoot,
) -> Result<(), String> {
    for directory in inventory()? {
        let expected = directory
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>();
        if sdk.directory_tree_paths(&directory.path)? != expected {
            return Err(format!(
                "fixed directory membership differs: {}",
                directory.path
            ));
        }
        for file in directory.files {
            let bytes = sdk.read(&file.path)?;
            if crate::source_closure::fingerprint::sha256_hex(&bytes) != file.sha256 {
                return Err(format!(
                    "fixed directory file identity differs: {}",
                    file.path
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn select(occurrence: &mut Occurrence, index: &SourceIndex) -> Result<(), String> {
    let query = occurrence
        .content
        .strip_suffix("/**/")
        .or_else(|| occurrence.content.strip_suffix("/**"));
    let directories = inventory()?;
    let Some(directory) = directories
        .into_iter()
        .find(|directory| Some(directory.path.as_str()) == query)
    else {
        return Ok(());
    };
    if directory.files.iter().any(|file| {
        index
            .get(&file.path)
            .is_none_or(|source| source.sha256 != file.sha256)
    }) {
        occurrence.unresolved = vec![SemanticUnresolved::PathNotAuthenticated];
        return Ok(());
    }
    occurrence.files = directory.files;
    occurrence.selection = SelectionOutcome::FileSet;
    occurrence.unresolved = vec![SemanticUnresolved::ExecutionEffect];
    Ok(())
}

#[cfg(test)]
#[path = "directory_set_tests.rs"]
mod tests;
