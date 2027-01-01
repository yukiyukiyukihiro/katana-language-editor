use super::super::{TestResult, fixture::Fixture, snapshot::Snapshot};
use super::{ASSET, SOURCE, schema::CaseId};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    os::unix::fs::MetadataExt,
    path::Path,
};

pub(super) struct FileState {
    bytes: BTreeMap<String, Vec<u8>>,
    directories: BTreeSet<String>,
    identity: Option<[u64; 2]>,
    retained: Option<File>,
}

#[derive(Serialize)]
pub(super) struct Files {
    document_path: &'static str,
    document_before: Vec<u8>,
    document_after: Vec<u8>,
    asset_path: &'static str,
    asset_before: Option<Vec<u8>>,
    asset_after: Option<Vec<u8>>,
    entries_before: Vec<String>,
    entries_after: Vec<String>,
    asset_directory_before: bool,
    asset_directory_after: bool,
    identity_before: Option<[u64; 2]>,
    identity_after: Option<[u64; 2]>,
    temporary_count: usize,
}

pub(super) fn capture(f: &Fixture, snapshot: &Snapshot) -> TestResult<FileState> {
    let mut bytes = BTreeMap::new();
    for (path, data) in &snapshot.filesystem {
        let relative = path.to_str().ok_or("non UTF-8 fixture entry")?;
        bytes.insert(relative.to_owned(), data.clone());
    }
    let mut directories = BTreeSet::new();
    collect_directories(f.directory.path(), f.directory.path(), &mut directories)?;
    let asset = f.directory.path().join(ASSET);
    let retained = if asset.try_exists()? {
        Some(File::open(&asset)?)
    } else {
        None
    };
    let identity = retained.as_ref().map(identity).transpose()?;
    Ok(FileState {
        bytes,
        directories,
        identity,
        retained,
    })
}

fn identity(file: &File) -> TestResult<[u64; 2]> {
    let info = file.metadata()?;
    assert!(info.is_file());
    Ok([info.dev(), info.ino()])
}

fn collect_directories(root: &Path, directory: &Path, found: &mut BTreeSet<String>) -> TestResult {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();
        let metadata = fs::symlink_metadata(&path)?;
        assert!(!metadata.file_type().is_symlink());
        if metadata.is_dir() {
            let relative = path
                .strip_prefix(root)?
                .to_str()
                .ok_or("non UTF-8 directory")?;
            found.insert(relative.to_owned());
            collect_directories(root, &path, found)?;
        }
    }
    Ok(())
}

pub(super) fn observe(before: FileState, after: FileState, id: CaseId) -> TestResult<Files> {
    let temporary_count = validate(&before, &after, id)?;
    Ok(Files {
        document_path: "a.md",
        document_before: document_bytes(&before)?,
        document_after: document_bytes(&after)?,
        asset_path: ASSET,
        asset_before: before.bytes.get(ASSET).cloned(),
        asset_after: after.bytes.get(ASSET).cloned(),
        entries_before: before.bytes.keys().cloned().collect(),
        entries_after: after.bytes.keys().cloned().collect(),
        asset_directory_before: before.directories.contains("images"),
        asset_directory_after: after.directories.contains("images"),
        identity_before: before.identity,
        identity_after: after.identity,
        temporary_count,
    })
}

fn document_bytes(state: &FileState) -> TestResult<Vec<u8>> {
    let bytes = state.bytes.get("a.md").ok_or("missing document file")?;
    assert_eq!(bytes, b"abc");
    Ok(bytes.clone())
}

fn validate(before: &FileState, after: &FileState, id: CaseId) -> TestResult<usize> {
    let mut expected = before.bytes.clone();
    let mut directories = before.directories.clone();
    validate_before(before, id);
    if id == CaseId::Insert {
        expected.insert(ASSET.to_owned(), SOURCE.to_vec());
        directories.insert("images".to_owned());
        assert!(after.identity.is_some());
    } else {
        assert_eq!(before.identity, after.identity);
    }
    if let Some(file) = &before.retained {
        assert_eq!(Some(identity(file)?), before.identity);
        assert_eq!(Some(identity(file)?), after.identity);
    }
    let temporary_count = after
        .bytes
        .keys()
        .filter(|key| !expected.contains_key(*key))
        .count()
        + after.directories.difference(&directories).count();
    assert_eq!(temporary_count, 0);
    assert_eq!(after.bytes, expected);
    assert_eq!(after.directories, directories);
    Ok(temporary_count)
}

fn validate_before(before: &FileState, id: CaseId) {
    assert_eq!(
        before.bytes.get("input.jpg").map(Vec::as_slice),
        Some(SOURCE)
    );
    if id == CaseId::PublishFailure {
        assert_eq!(
            before.bytes.get(ASSET).map(Vec::as_slice),
            Some(b"old".as_slice())
        );
        assert!(before.identity.is_some());
        assert!(before.directories.contains("images"));
    } else {
        assert!(!before.bytes.contains_key(ASSET));
        assert!(before.identity.is_none());
        assert!(!before.directories.contains("images"));
    }
}
