use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

use tar::{Archive, EntryType};

use super::CappedReader;

type ArchiveEntry = (String, Vec<u8>);

pub(super) fn collect<R: Read, T>(
    archive: &mut Archive<CappedReader<R>>,
    prefix: &str,
    mut record: impl FnMut(&str, Vec<u8>) -> Option<T>,
) -> Result<BTreeMap<String, T>, String> {
    let mut records = BTreeMap::new();
    let mut paths = BTreeSet::new();
    let mut rust_paths = BTreeSet::new();
    {
        let entries = archive
            .entries()
            .map_err(|error| format!("egui registry archive cannot be read: {error}"))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("egui registry archive is malformed: {error}"))?;
            if let Some((path, data)) = read_entry(entry, prefix, &mut paths, &mut rust_paths)? {
                records.extend(record(&path, data).map(|value| (path, value)));
            }
        }
    }
    Ok(records)
}

fn read_entry<R: Read>(
    mut entry: tar::Entry<'_, CappedReader<R>>,
    prefix: &str,
    paths: &mut BTreeSet<String>,
    rust_paths: &mut BTreeSet<String>,
) -> Result<Option<ArchiveEntry>, String> {
    let Some(relative) = member_path(&entry, prefix, paths, rust_paths)? else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    entry
        .read_to_end(&mut bytes)
        .map_err(|error| format!("egui registry archive Rust member cannot be read: {error}"))?;
    Ok(Some((relative, bytes)))
}

fn member_path<R: Read>(
    entry: &tar::Entry<'_, CappedReader<R>>,
    prefix: &str,
    paths: &mut BTreeSet<String>,
    rust_paths: &mut BTreeSet<String>,
) -> Result<Option<String>, String> {
    let kind = entry.header().entry_type();
    let raw = raw_header_path(entry.header())?;
    archive_relative_path(&raw, prefix, kind.is_dir())?;
    let path = entry.path_bytes().to_vec();
    let path = std::str::from_utf8(&path)
        .map_err(|_| "egui registry archive has a non-UTF-8 path".to_owned())?;
    let relative = archive_relative_path(path, prefix, kind.is_dir())?;
    if !paths.insert(relative.to_owned()) {
        return Err(format!(
            "egui registry archive has a duplicate path: {relative}"
        ));
    }
    if kind.is_dir() {
        return Ok(None);
    }
    if kind != EntryType::Regular {
        return Err("egui registry archive has an unsupported non-regular entry".into());
    }
    if relative.ends_with(".rs") && !rust_paths.insert(relative.to_owned()) {
        return Err(format!(
            "egui registry archive has a duplicate Rust path: {relative}"
        ));
    }
    Ok(Some(relative.to_owned()))
}

fn raw_header_path(header: &tar::Header) -> Result<String, String> {
    let path = header.path_bytes();
    std::str::from_utf8(&path)
        .map(str::to_owned)
        .map_err(|_| "egui registry archive has a non-UTF-8 raw header path".into())
}

fn archive_relative_path<'a>(
    path: &'a str,
    prefix: &str,
    directory: bool,
) -> Result<&'a str, String> {
    let Some(relative) = path.strip_prefix(prefix) else {
        return Err(format!(
            "egui registry archive entry has an invalid package prefix: {path:?}"
        ));
    };
    if directory && relative.is_empty() {
        return Ok(relative);
    }
    let relative = if directory {
        relative.strip_suffix('/').unwrap_or(relative)
    } else {
        relative
    };
    if invalid_relative_path(relative) {
        return Err(format!(
            "egui registry archive entry has an invalid path: {path:?}"
        ));
    }
    Ok(relative)
}

fn invalid_relative_path(relative: &str) -> bool {
    relative.is_empty()
        || relative.starts_with('/')
        || relative.contains('\\')
        || has_windows_prefix(relative)
        || relative
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
}

fn has_windows_prefix(path: &str) -> bool {
    path.as_bytes().get(1).is_some_and(|colon| *colon == b':')
        && path.as_bytes()[0].is_ascii_alphabetic()
}
