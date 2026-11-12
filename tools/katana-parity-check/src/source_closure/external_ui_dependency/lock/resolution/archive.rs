use std::fs;
use std::path::{Component, Path, PathBuf};

use super::LockPackage;
#[cfg(test)]
use crate::source_closure::external_ui_dependency::PACKAGE;

#[cfg(test)]
pub(in crate::source_closure::external_ui_dependency) fn resolve_package_archive(
    root: &Path,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    resolve_named_package_archive(root, PACKAGE, lock, unresolved)
}

pub(in crate::source_closure::external_ui_dependency) fn resolve_named_package_archive(
    root: &Path,
    name: &str,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    let expected = format!("{name}-{}", lock.version);
    let archive = archive_path(root, name, &expected, unresolved)?;
    check_archive_file(archive, name, unresolved)
}

fn archive_path(
    root: &Path,
    name: &str,
    expected: &str,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    if root.file_name().and_then(|name| name.to_str()) != Some(expected) {
        unresolved.push(format!(
            "resolved {name} source root does not match its fixed package version"
        ));
        return None;
    }
    let cache = registry_cache_directory(root, name, unresolved)?;
    Some(cache.join(format!("{expected}.crate")))
}

fn registry_cache_directory(
    root: &Path,
    name: &str,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    let Some(registry) = root.parent() else {
        return unknown_registry_layout(name, unresolved);
    };
    let Some(src) = registry.parent() else {
        return unknown_registry_layout(name, unresolved);
    };
    let Some(registry_name) = registry.file_name() else {
        return unknown_registry_layout(name, unresolved);
    };
    if src.file_name().and_then(|name| name.to_str()) != Some("src")
        || registry_name.to_str().is_none()
        || root
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return unknown_registry_layout(name, unresolved);
    }
    src.parent()
        .map(|parent| parent.join("cache").join(registry_name))
}

fn unknown_registry_layout(name: &str, unresolved: &mut Vec<String>) -> Option<PathBuf> {
    unresolved.push(format!(
        "resolved {name} source root has an unknown registry layout"
    ));
    None
}

fn check_archive_file(
    archive: PathBuf,
    name: &str,
    unresolved: &mut Vec<String>,
) -> Option<PathBuf> {
    match fs::symlink_metadata(&archive) {
        Ok(metadata) if metadata.file_type().is_file() && !metadata.file_type().is_symlink() => {
            Some(archive)
        }
        Ok(_) => {
            unresolved.push(format!(
                "{name} registry archive is not a regular file: {}",
                archive.display()
            ));
            None
        }
        Err(error) => {
            unresolved.push(format!(
                "{name} registry archive is unavailable: {}: {error}",
                archive.display()
            ));
            None
        }
    }
}
