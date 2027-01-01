use std::path::MAIN_SEPARATOR;
use std::path::{Path, PathBuf};

mod fixed_ui_source;
mod icon_reexport;
mod identity;
mod module_path;
use module_path::{crate_roots, current_module_segments, module_segments};
mod widget_reexport;

use identity::{ProbeResult, SourcePathIdentity};

pub(super) fn resolve_module_path(root: &Path, current: &Path, module: &str) -> Option<PathBuf> {
    crate_roots(root, current)?;
    let current_file = current.file_name()?.to_str()?;
    let base = match current_file {
        "lib.rs" | "main.rs" | "mod.rs" => current.parent()?.to_path_buf(),
        _ => current.parent()?.join(current.file_stem()?.to_str()?),
    };
    let candidates = [
        base.join(format!("{module}.rs")),
        base.join(module).join("mod.rs"),
    ];
    for candidate in candidates {
        match SourcePathIdentity::probe(root, &candidate) {
            ProbeResult::Present(identity) => return Some(identity.path().to_path_buf()),
            ProbeResult::Missing => {}
            ProbeResult::Rejected(_) => return None,
        }
    }
    None
}

pub(super) fn resolve_rust_name_path_candidates(
    root: &Path,
    current: &Path,
    segments: &[String],
) -> Result<Vec<PathBuf>, String> {
    let Some(first) = segments.first().map(String::as_str) else {
        return Ok(Vec::new());
    };
    let Some((_, crate_src)) = crate_roots(root, current) else {
        return Ok(Vec::new());
    };
    let local_depth = current_module_segments(current, &crate_src).len();
    if first == "Self" || (first == "super" && local_depth == 0) {
        return Ok(Vec::new());
    }
    if first == "crate" {
        let path = resolve_crate_reexport(root, &crate_src, &segments[1..])?;
        if let Some(path) = path {
            return Ok(vec![path]);
        }
    }
    Ok(resolve_module_candidates(
        root, &crate_src, first, segments, current,
    ))
}

fn resolve_crate_reexport(
    root: &Path,
    crate_src: &Path,
    segments: &[String],
) -> Result<Option<PathBuf>, String> {
    match icon_reexport::resolve(root, crate_src, segments)? {
        Some(path) => Ok(Some(path)),
        None => widget_reexport::resolve(root, crate_src, segments),
    }
}

fn resolve_module_candidates(
    root: &Path,
    crate_src: &Path,
    first: &str,
    segments: &[String],
    current: &Path,
) -> Vec<PathBuf> {
    let local_depth = current_module_segments(current, crate_src).len();
    let module_segments = module_segments(first, segments, current, crate_src);
    let base_len = match first {
        "crate" => 0,
        "super" => local_depth.saturating_sub(1),
        _ => local_depth,
    };
    deepest_source_candidates(root, crate_src, &module_segments, base_len)
}

pub(super) fn verified_reexport_path(
    target: &str,
    symbol: &str,
    verify: impl Fn(&str, &str) -> bool,
) -> Option<String> {
    let prefix = format!("{}/", fixed_ui_source::UI_SOURCE);
    let target = target.strip_prefix(&prefix)?;
    let pinned = |path: &str, sha: &str| verify(&format!("{prefix}{path}"), sha);
    let previous = icon_reexport::previous_module(target, symbol, &pinned)
        .or_else(|| widget_reexport::previous_module(target, symbol, &pinned))?;
    Some(format!("{prefix}{previous}"))
}

fn deepest_source_candidates(
    root: &Path,
    crate_src: &Path,
    module_segments: &[String],
    base_len: usize,
) -> Vec<PathBuf> {
    for take in (base_len.saturating_add(1)..=module_segments.len()).rev() {
        let path = &module_segments[..take];
        let mut level = Vec::new();
        for candidate in path_candidates(crate_src, path) {
            match SourcePathIdentity::probe(root, &candidate) {
                ProbeResult::Present(identity) => append_unique_path(&mut level, identity.path()),
                ProbeResult::Missing => {}
                ProbeResult::Rejected(_) => return Vec::new(),
            }
        }
        if !level.is_empty() {
            return level;
        }
    }
    Vec::new()
}

fn append_unique_path(paths: &mut Vec<PathBuf>, path: &Path) {
    if !paths.iter().any(|existing| existing == path) {
        paths.push(path.to_path_buf());
    }
}

fn path_candidates(base: &Path, segments: &[String]) -> Vec<PathBuf> {
    let mut joined = base.to_path_buf();
    for segment in segments {
        joined.push(segment);
    }
    let mut direct = joined.clone();
    direct.set_extension("rs");
    let mut module = joined;
    module.push("mod.rs");
    vec![direct, module]
}

pub(super) fn relative_path(root: &Path, target: &Path) -> String {
    target
        .strip_prefix(root)
        .unwrap_or(target)
        .to_string_lossy()
        .replace(MAIN_SEPARATOR, "/")
}

pub(super) fn validate_source_path(root: &Path, target: &Path) -> Result<PathBuf, String> {
    SourcePathIdentity::new(root, target).map(|identity| identity.path().to_path_buf())
}

#[cfg(test)]
mod path_resolution_tests;
