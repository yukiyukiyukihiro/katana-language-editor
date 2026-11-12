use std::collections::BTreeMap;
#[cfg(test)]
use std::collections::BTreeSet;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use flate2::read::GzDecoder;
#[cfg(test)]
use serde_json::Value;
use tar::Archive;

use super::super::super::fingerprint::sha256_hex;
use super::super::lock::LockPackage;

#[path = "archive/entries.rs"]
mod entries;

const MAX_COMPRESSED_BYTES: u64 = 64 * 1024 * 1024;
const MAX_DECOMPRESSED_BYTES: u64 = 256 * 1024 * 1024;

#[cfg(test)]
pub(super) fn rust_file_hashes(
    archive_path: &Path,
    lock: &LockPackage,
    checksum_files: &serde_json::Map<String, Value>,
) -> Result<BTreeMap<String, String>, String> {
    let hashes = file_hashes_from_archive(archive_path, lock)?
        .into_iter()
        .filter(|(path, _)| path.ends_with(".rs"))
        .collect::<BTreeMap<_, _>>();
    let manifest_paths = checksum_files
        .keys()
        .filter(|path| path.ends_with(".rs"))
        .cloned()
        .collect::<BTreeSet<_>>();
    let archive_paths = hashes.keys().cloned().collect::<BTreeSet<_>>();
    if archive_paths != manifest_paths {
        return Err("egui registry archive Rust paths differ from checksum manifest".into());
    }
    Ok(hashes)
}

pub(super) fn file_hashes_from_archive(
    archive_path: &Path,
    lock: &LockPackage,
) -> Result<BTreeMap<String, String>, String> {
    let compressed = read_verified_bytes(archive_path, lock)?;
    verified_archive_entries(&compressed, lock, |_, bytes| {
        Some(sha256_hex(&bytes).trim_start_matches("sha256:").to_owned())
    })
}

pub(super) fn rust_sources_from_archive(
    compressed: &[u8],
    lock: &LockPackage,
) -> Result<BTreeMap<String, Vec<u8>>, String> {
    rust_sources_from_named_archive(compressed, "egui", lock)
}

pub(super) fn rust_sources_from_named_archive(
    compressed: &[u8],
    name: &str,
    lock: &LockPackage,
) -> Result<BTreeMap<String, Vec<u8>>, String> {
    verify_named_compressed_bytes(compressed, name, lock)?;
    verified_named_archive_entries(compressed, name, lock, |path, bytes| {
        path.ends_with(".rs").then_some(bytes)
    })
}

fn verified_archive_entries<T>(
    compressed: &[u8],
    lock: &LockPackage,
    record: impl FnMut(&str, Vec<u8>) -> Option<T>,
) -> Result<BTreeMap<String, T>, String> {
    verified_named_archive_entries(compressed, "egui", lock, record)
}

fn verified_named_archive_entries<T>(
    compressed: &[u8],
    name: &str,
    lock: &LockPackage,
    record: impl FnMut(&str, Vec<u8>) -> Option<T>,
) -> Result<BTreeMap<String, T>, String> {
    let prefix = format!("{name}-{}/", lock.version);
    let decoder = GzDecoder::new(compressed);
    let mut archive = Archive::new(CappedReader::new(decoder));
    let records = entries::collect(&mut archive, &prefix, record)?;
    let mut decoder = archive.into_inner();
    io::copy(&mut decoder, &mut io::sink())
        .map_err(|error| format!("{name} registry archive is malformed: {error}"))?;
    Ok(records)
}

pub(in crate::source_closure::external_ui_dependency) fn read_verified_bytes(
    archive_path: &Path,
    lock: &LockPackage,
) -> Result<Vec<u8>, String> {
    read_named_verified_bytes(archive_path, "egui", lock)
}

pub(in crate::source_closure::external_ui_dependency) fn read_named_verified_bytes(
    archive_path: &Path,
    name: &str,
    lock: &LockPackage,
) -> Result<Vec<u8>, String> {
    let file = File::open(archive_path)
        .map_err(|error| format!("{name} registry archive is unavailable: {error}"))?;
    let mut compressed = Vec::new();
    file.take(MAX_COMPRESSED_BYTES + 1)
        .read_to_end(&mut compressed)
        .map_err(|error| format!("{name} registry archive is unreadable: {error}"))?;
    verify_named_compressed_bytes(&compressed, name, lock)?;
    Ok(compressed)
}

fn verify_named_compressed_bytes(
    compressed: &[u8],
    name: &str,
    lock: &LockPackage,
) -> Result<(), String> {
    if compressed.len() as u64 > MAX_COMPRESSED_BYTES {
        return Err(format!(
            "{name} registry archive exceeds 64MiB compressed limit"
        ));
    }
    if sha256_hex(compressed).strip_prefix("sha256:") != Some(lock.checksum.as_str()) {
        return Err(format!(
            "{name} registry archive differs from Cargo.lock checksum"
        ));
    }
    Ok(())
}

struct CappedReader<R> {
    reader: R,
    read: u64,
}

impl<R> CappedReader<R> {
    fn new(reader: R) -> Self {
        Self { reader, read: 0 }
    }
}

impl<R: Read> Read for CappedReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let remaining = MAX_DECOMPRESSED_BYTES.saturating_sub(self.read) as usize;
        if remaining == 0 {
            let mut byte = [0];
            return match self.reader.read(&mut byte)? {
                0 => Ok(0),
                _ => Err(io::Error::other(
                    "egui registry archive exceeds 256MiB decompressed limit",
                )),
            };
        }
        let length = buffer.len().min(remaining);
        let read = self.reader.read(&mut buffer[..length])?;
        self.read += read as u64;
        Ok(read)
    }
}

#[cfg(test)]
#[path = "archive_reader_tests.rs"]
mod reader_tests;
