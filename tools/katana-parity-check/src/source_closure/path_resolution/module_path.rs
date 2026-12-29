use std::path::{Path, PathBuf};

pub(super) fn module_segments(
    first: &str,
    segments: &[String],
    current: &Path,
    crate_src: &Path,
) -> Vec<String> {
    if first == "crate" {
        return segments.iter().skip(1).cloned().collect();
    }
    let mut base = current_module_segments(current, crate_src);
    match first {
        "self" => base.extend(segments.iter().skip(1).cloned()),
        "super" => {
            if !base.is_empty() {
                base.pop();
            }
            base.extend(segments.iter().skip(1).cloned());
        }
        _ => base.extend(segments.iter().cloned()),
    }
    base
}

pub(super) fn current_module_segments(current: &Path, crate_src: &Path) -> Vec<String> {
    let relative = current.strip_prefix(crate_src).unwrap_or(current);
    let mut segments = relative
        .components()
        .filter_map(|component| {
            component
                .as_os_str()
                .to_str()
                .map(|value| value.to_string())
        })
        .collect::<Vec<_>>();
    if segments.last().map(String::as_str) == Some("mod.rs") {
        let _ = segments.pop();
        return segments;
    }
    normalize_file_module(segments, current)
}

fn normalize_file_module(mut segments: Vec<String>, current: &Path) -> Vec<String> {
    let Some(stem) = current.file_stem().and_then(|name| name.to_str()) else {
        return segments;
    };
    if matches!(stem, "lib" | "main") {
        let _ = segments.pop();
    } else if stem != "mod"
        && let Some(last) = segments.last_mut()
    {
        *last = stem.to_string();
    }
    segments
}

pub(super) fn crate_roots(root: &Path, current: &Path) -> Option<(PathBuf, PathBuf)> {
    let mut cursor = current.parent();
    while let Some(dir) = cursor {
        if dir.file_name().is_some_and(|name| name == "src") {
            let crate_root = dir.parent()?.to_path_buf();
            return Some((crate_root, dir.to_path_buf()));
        }
        cursor = dir.parent();
    }
    let fallback = root.join("src");
    if fallback.exists() {
        return Some((root.to_path_buf(), fallback));
    }
    None
}
