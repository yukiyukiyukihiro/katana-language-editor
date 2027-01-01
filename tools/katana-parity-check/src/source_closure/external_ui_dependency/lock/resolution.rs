use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::LockPackage;
use crate::system::ProcessService;

#[path = "resolution/archive.rs"]
mod archive;
pub(in crate::source_closure::external_ui_dependency) use archive::resolve_named_package_archive;
#[cfg(test)]
pub(in crate::source_closure::external_ui_dependency) use archive::resolve_package_archive;

pub(in crate::source_closure::external_ui_dependency) fn resolve_named_package_root(
    reference_root: &Path,
    name: &str,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    let output = metadata_output(reference_root, name, unresolved)?;
    resolve_metadata_root(&output, name, lock, unresolved)
}

fn metadata_output(
    reference_root: &Path,
    name: &str,
    unresolved: &mut Vec<String>,
) -> Option<Vec<u8>> {
    let output = ProcessService::create_command("cargo")
        .args(["metadata", "--locked", "--offline", "--format-version", "1"])
        .arg("--manifest-path")
        .arg(reference_root.join("Cargo.toml"))
        .output();
    match output {
        Ok(output) if output.status.success() => Some(output.stdout),
        Ok(output) => {
            unresolved.push(format!(
                "cargo metadata could not resolve fixed {name} source: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
            None
        }
        Err(error) => {
            unresolved.push(format!(
                "cargo metadata could not run for fixed reference: {error}"
            ));
            None
        }
    }
}

fn resolve_metadata_root(
    stdout: &[u8],
    name: &str,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    let metadata: Value = match serde_json::from_slice(stdout) {
        Ok(value) => value,
        Err(error) => {
            unresolved.push(format!("cargo metadata JSON parse failure: {error}"));
            return None;
        }
    };
    let package = unique_metadata_package(&metadata, name, lock, unresolved)?;
    existing_package_root(package, name, unresolved)
}

fn unique_metadata_package<'a>(
    metadata: &'a Value,
    name: &str,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<&'a Value> {
    let matches = metadata
        .get("packages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|package| {
            package.get("name").and_then(Value::as_str) == Some(name)
                && package.get("version").and_then(Value::as_str) == Some(lock.version.as_str())
                && package.get("source").and_then(Value::as_str) == Some(lock.source.as_str())
        })
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        unresolved.push(format!(
            "fixed cargo metadata resolves {} matching {name} packages",
            matches.len()
        ));
        return None;
    }
    Some(matches[0])
}

fn existing_package_root(
    package: &Value,
    name: &str,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    let manifest = package.get("manifest_path").and_then(Value::as_str)?;
    let root = Path::new(manifest).parent()?.to_path_buf();
    if !root.is_dir() {
        unresolved.push(format!(
            "resolved {name} source directory is unavailable: {}",
            root.display()
        ));
        None
    } else {
        Some(root)
    }
}
