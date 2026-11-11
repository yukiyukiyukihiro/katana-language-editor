use std::fs;
use std::path::{Component, Path, PathBuf};

use serde_json::Value;

use super::super::{LockPackage, PACKAGE};
use crate::system::ProcessService;

pub(in crate::source_closure::external_ui_dependency) fn resolve_package_root(
    reference_root: &Path,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    let output = metadata_output(reference_root, unresolved)?;
    resolve_metadata_root(&output, lock, unresolved)
}

fn metadata_output(reference_root: &Path, unresolved: &mut Vec<String>) -> Option<Vec<u8>> {
    let output = ProcessService::create_command("cargo")
        .args(["metadata", "--locked", "--offline", "--format-version", "1"])
        .arg("--manifest-path")
        .arg(reference_root.join("Cargo.toml"))
        .output();
    match output {
        Ok(output) if output.status.success() => Some(output.stdout),
        Ok(output) => {
            unresolved.push(format!(
                "cargo metadata could not resolve fixed egui source: {}",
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
    let package = unique_metadata_package(&metadata, lock, unresolved)?;
    existing_package_root(package, unresolved)
}

fn unique_metadata_package<'a>(
    metadata: &'a Value,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<&'a Value> {
    let matches = metadata
        .get("packages")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|package| {
            package.get("name").and_then(Value::as_str) == Some(PACKAGE)
                && package.get("version").and_then(Value::as_str) == Some(lock.version.as_str())
                && package.get("source").and_then(Value::as_str) == Some(lock.source.as_str())
        })
        .collect::<Vec<_>>();
    if matches.len() != 1 {
        unresolved.push(format!(
            "fixed cargo metadata resolves {} matching egui packages",
            matches.len()
        ));
        return None;
    }
    Some(matches[0])
}

fn existing_package_root(package: &Value, unresolved: &mut Vec<String>) -> Option<PathBuf> {
    let manifest = package.get("manifest_path").and_then(Value::as_str)?;
    let root = Path::new(manifest).parent()?.to_path_buf();
    if !root.is_dir() {
        unresolved.push(format!(
            "resolved egui source directory is unavailable: {}",
            root.display()
        ));
        None
    } else {
        Some(root)
    }
}

pub(in crate::source_closure::external_ui_dependency) fn resolve_package_archive(
    root: &Path,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    let expected = format!("{PACKAGE}-{}", lock.version);
    let archive = archive_path(root, &expected, unresolved)?;
    check_archive_file(archive, unresolved)
}

fn archive_path(root: &Path, expected: &str, unresolved: &mut Vec<String>) -> Option<PathBuf> {
    if root.file_name().and_then(|name| name.to_str()) != Some(expected) {
        unresolved
            .push("resolved egui source root does not match its fixed package version".into());
        return None;
    }
    let cache = registry_cache_directory(root, unresolved)?;
    Some(cache.join(format!("{expected}.crate")))
}

fn registry_cache_directory(root: &Path, unresolved: &mut Vec<String>) -> Option<PathBuf> {
    let Some(registry) = root.parent() else {
        return unknown_registry_layout(unresolved);
    };
    let Some(src) = registry.parent() else {
        return unknown_registry_layout(unresolved);
    };
    let Some(registry_name) = registry.file_name() else {
        return unknown_registry_layout(unresolved);
    };
    if src.file_name().and_then(|name| name.to_str()) != Some("src")
        || registry_name.to_str().is_none()
        || root
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return unknown_registry_layout(unresolved);
    }
    src.parent()
        .map(|parent| parent.join("cache").join(registry_name))
}

fn unknown_registry_layout(unresolved: &mut Vec<String>) -> Option<PathBuf> {
    unresolved.push("resolved egui source root has an unknown registry layout".into());
    None
}

fn check_archive_file(archive: PathBuf, unresolved: &mut Vec<String>) -> Option<PathBuf> {
    match fs::symlink_metadata(&archive) {
        Ok(metadata) if metadata.file_type().is_file() && !metadata.file_type().is_symlink() => {
            Some(archive)
        }
        Ok(_) => {
            unresolved.push(format!(
                "egui registry archive is not a regular file: {}",
                archive.display()
            ));
            None
        }
        Err(error) => {
            unresolved.push(format!(
                "egui registry archive is unavailable: {}: {error}",
                archive.display()
            ));
            None
        }
    }
}
