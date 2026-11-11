use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

pub(super) struct SourcePathIdentity {
    logical_path: PathBuf,
}

pub(super) enum ProbeResult {
    Missing,
    Rejected(String),
    Present(SourcePathIdentity),
}

#[cfg(test)]
#[path = "identity_tests.rs"]
mod tests;

impl SourcePathIdentity {
    pub(super) fn new(root: &Path, requested: &Path) -> Result<Self, String> {
        match Self::probe(root, requested) {
            ProbeResult::Present(identity) => Ok(identity),
            ProbeResult::Missing => Err(format!("source path is missing: {}", requested.display())),
            ProbeResult::Rejected(reason) => Err(reason),
        }
    }

    pub(super) fn probe(root: &Path, requested: &Path) -> ProbeResult {
        match probe_logical_path(root, requested) {
            Ok(logical_path) => ProbeResult::Present(Self { logical_path }),
            Err(rejection) => rejection,
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.logical_path
    }
}

fn probe_logical_path(root: &Path, requested: &Path) -> Result<PathBuf, ProbeResult> {
    let canonical_root = canonical_source_root(root)?;
    let relative = checked_relative_path(root, &canonical_root, requested)?;
    let logical_path = probe_components(canonical_root.clone(), relative, requested)?;
    verify_resolved_file(&logical_path, requested)?;
    Ok(logical_path)
}

fn canonical_source_root(root: &Path) -> Result<PathBuf, ProbeResult> {
    let path = root
        .canonicalize()
        .map_err(|error| ProbeResult::Rejected(format!("source root is unavailable: {error}")))?;
    if !path.is_dir() {
        return Err(ProbeResult::Rejected(
            "source root is not a directory".to_string(),
        ));
    }
    Ok(path)
}

fn checked_relative_path<'a>(
    root: &Path,
    canonical_root: &Path,
    requested: &'a Path,
) -> Result<&'a Path, ProbeResult> {
    if !requested.is_absolute() {
        return Err(ProbeResult::Rejected(format!(
            "source path is not absolute: {}",
            requested.display()
        )));
    }
    let relative = requested
        .strip_prefix(root)
        .or_else(|_| requested.strip_prefix(canonical_root))
        .map_err(|_| {
            ProbeResult::Rejected(format!(
                "source path is outside the source root: {}",
                requested.display()
            ))
        })?;
    if relative
        .components()
        .any(|component| !matches!(component, Component::Normal(name) if name.to_str().is_some()))
    {
        return Err(ProbeResult::Rejected(format!(
            "source path is not normalized UTF-8: {}",
            requested.display()
        )));
    }
    Ok(relative)
}

fn probe_components(
    mut logical_path: PathBuf,
    relative: &Path,
    requested: &Path,
) -> Result<PathBuf, ProbeResult> {
    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(ProbeResult::Rejected(format!(
                "source path is not normalized: {}",
                requested.display()
            )));
        };
        if name.to_str().is_none() {
            return Err(ProbeResult::Rejected(format!(
                "source path is not UTF-8: {}",
                requested.display()
            )));
        }
        logical_path.push(name);
        reject_symlink(&logical_path)?;
    }
    Ok(logical_path)
}

fn reject_symlink(logical_path: &Path) -> Result<(), ProbeResult> {
    let metadata = fs::symlink_metadata(logical_path).map_err(|error| {
        probe_error(error, || {
            format!(
                "source path component is unavailable {}",
                logical_path.display()
            )
        })
    })?;
    if metadata.file_type().is_symlink() {
        return Err(ProbeResult::Rejected(format!(
            "source path contains a symlink: {}",
            logical_path.display()
        )));
    }
    Ok(())
}

fn verify_resolved_file(logical_path: &Path, requested: &Path) -> Result<(), ProbeResult> {
    let unavailable = |error| {
        probe_error(error, || {
            format!("source path is unavailable {}", logical_path.display())
        })
    };
    let resolved = logical_path.canonicalize().map_err(unavailable)?;
    if resolved != logical_path {
        return Err(ProbeResult::Rejected(format!(
            "source path resolves to a different identity: {}",
            requested.display()
        )));
    }
    let metadata = fs::metadata(logical_path).map_err(unavailable)?;
    if !metadata.is_file() {
        return Err(ProbeResult::Rejected(format!(
            "source path is not a file: {}",
            logical_path.display()
        )));
    }
    Ok(())
}

fn probe_error(error: std::io::Error, context: impl FnOnce() -> String) -> ProbeResult {
    if error.kind() == ErrorKind::NotFound {
        ProbeResult::Missing
    } else {
        ProbeResult::Rejected(format!("{}: {error}", context()))
    }
}
