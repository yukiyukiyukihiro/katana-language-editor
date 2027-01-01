use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::super::super::super::fingerprint::sha256_hex;
use super::super::super::lock::LockPackage;
use super::super::{archive, checksum, path_validation, source_tree};

type FileHashes = BTreeMap<String, String>;
type VerifiedArchiveHashes = (Option<FileHashes>, FileHashes);

pub(super) fn verified_archive_hashes(
    root: &Path,
    archive_path: &Path,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<VerifiedArchiveHashes> {
    let checksum = read_checksum(root, lock, unresolved)?;
    let archive_files = read_archive(archive_path, lock, unresolved)?;
    check_archive_manifest(&checksum, &archive_files, unresolved);
    let archive_hashes = rust_hashes(archive_files);
    check_source_tree(root, &archive_hashes, unresolved);
    unresolved.is_empty().then_some((checksum, archive_hashes))
}

fn read_checksum(
    root: &Path,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<Option<BTreeMap<String, String>>> {
    match checksum::optional_file_hashes(root, &lock.checksum) {
        Ok(checksum) => Some(checksum),
        Err(error) => {
            unresolved.push(error);
            None
        }
    }
}

fn read_archive(
    archive_path: &Path,
    lock: &LockPackage,
    unresolved: &mut Vec<String>,
) -> Option<BTreeMap<String, String>> {
    match archive::file_hashes_from_archive(archive_path, lock) {
        Ok(hashes) => Some(hashes),
        Err(error) => {
            unresolved.push(error);
            None
        }
    }
}

fn check_archive_manifest(
    checksum: &Option<BTreeMap<String, String>>,
    archive_files: &BTreeMap<String, String>,
    unresolved: &mut Vec<String>,
) {
    if checksum
        .as_ref()
        .is_some_and(|expected| expected != archive_files)
    {
        unresolved.push("egui registry archive files differ from checksum manifest".into());
    }
}

fn rust_hashes(archive_files: BTreeMap<String, String>) -> BTreeMap<String, String> {
    archive_files
        .into_iter()
        .filter(|(path, _)| path.ends_with(".rs"))
        .collect()
}

fn check_source_tree(
    root: &Path,
    archive_hashes: &BTreeMap<String, String>,
    unresolved: &mut Vec<String>,
) {
    match source_tree::rust_paths(root) {
        Ok(paths) if paths == archive_hashes.keys().cloned().collect() => {}
        Ok(_) => unresolved.push("egui source Rust paths differ from registry archive".into()),
        Err(error) => unresolved.push(error),
    }
}

pub(super) fn source_bytes(
    root: &Path,
    archive_hashes: &BTreeMap<String, String>,
    checksum_hashes: Option<&BTreeMap<String, String>>,
    unresolved: &mut Vec<String>,
) -> BTreeMap<String, Vec<u8>> {
    let mut sources = BTreeMap::new();
    for (relative, archive_hash) in archive_hashes {
        if let Some(bytes) =
            verified_source_bytes(root, relative, archive_hash, checksum_hashes, unresolved)
        {
            sources.insert(relative.clone(), bytes);
        }
    }
    sources
}

fn verified_source_bytes(
    root: &Path,
    relative: &str,
    archive_hash: &str,
    checksum_hashes: Option<&BTreeMap<String, String>>,
    unresolved: &mut Vec<String>,
) -> Option<Vec<u8>> {
    let path = match path_validation::source_path(root, relative) {
        Ok(path) => path,
        Err(error) => {
            unresolved.push(error);
            return None;
        }
    };
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            unresolved.push(format!("egui source file unreadable: {relative}: {error}"));
            return None;
        }
    };
    check_source_hash(relative, &bytes, archive_hash, checksum_hashes, unresolved).then_some(bytes)
}

fn check_source_hash(
    relative: &str,
    bytes: &[u8],
    archive_hash: &str,
    checksum_hashes: Option<&BTreeMap<String, String>>,
    unresolved: &mut Vec<String>,
) -> bool {
    let actual = sha256_hex(bytes);
    let actual = actual.trim_start_matches("sha256:");
    let checksum_matches = !checksum_hashes
        .and_then(|hashes| hashes.get(relative))
        .is_some_and(|expected| expected != actual);
    if actual == archive_hash && checksum_matches {
        return true;
    }
    unresolved.push(format!("egui source/hash mismatch: {relative}"));
    false
}
