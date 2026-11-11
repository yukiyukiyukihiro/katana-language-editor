use super::{
    TestResult,
    grant::{LockRecord, NativeGrant},
    receipt::AppEvidence,
};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::{
    fs::{self, File, Metadata, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

const DIRECTORY_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;
const MODE_MASK: u32 = 0o777;
const LOCK_LIMIT: u64 = 8192;
const RECEIPT_LIMIT: usize = 64 * 1024;

pub(super) fn canonical_root(raw: String) -> TestResult<PathBuf> {
    let root = PathBuf::from(raw);
    assert!(root.is_absolute() && root.is_dir());
    assert_eq!(fs::canonicalize(&root)?, root);
    Ok(root)
}

pub(super) fn private_file(path: &Path, root: &Path) -> TestResult<Metadata> {
    let info = fs::symlink_metadata(path)?;
    assert!(info.is_file() && !info.file_type().is_symlink());
    assert_eq!(info.mode() & MODE_MASK, FILE_MODE);
    assert_eq!(info.nlink(), 1);
    assert_eq!(info.uid(), fs::metadata(root)?.uid());
    Ok(info)
}

pub(super) fn private_directory(path: &Path, root: &Path) -> TestResult<Metadata> {
    let info = fs::symlink_metadata(path)?;
    assert!(info.is_dir() && !info.file_type().is_symlink());
    assert_eq!(info.mode() & MODE_MASK, DIRECTORY_MODE);
    assert_eq!(info.uid(), fs::metadata(root)?.uid());
    assert_eq!(fs::canonicalize(path)?, path);
    assert_eq!(path.parent(), Some(root));
    assert!(fs::read_dir(path)?.next().transpose()?.is_none());
    Ok(info)
}

pub(super) fn verify(grant: &NativeGrant) -> TestResult {
    assert_eq!(fs::canonicalize(&grant.runner_temp)?, grant.runner_temp);
    let lock = private_file(&grant.lock_path, &grant.runner_temp)?;
    let directory = private_directory(&grant.directory, &grant.runner_temp)?;
    same_file(&grant.lock_identity, &lock)?;
    same_file(&grant.directory_identity, &directory)?;
    Ok(())
}

pub(super) fn lock_record(grant: &NativeGrant) -> TestResult<LockRecord> {
    let mut file = File::open(&grant.lock_path)?;
    same_file(&grant.lock_identity, &file.metadata()?)?;
    let mut raw = Vec::new();
    Read::by_ref(&mut file)
        .take(LOCK_LIMIT + 1)
        .read_to_end(&mut raw)?;
    assert!(raw.len() as u64 <= LOCK_LIMIT);
    let record = serde_json::from_slice(&raw)?;
    same_file(
        &grant.lock_identity,
        &fs::symlink_metadata(&grant.lock_path)?,
    )?;
    Ok(record)
}

fn same_file(expected: &Metadata, actual: &Metadata) -> TestResult {
    assert_eq!(
        (actual.dev(), actual.ino()),
        (expected.dev(), expected.ino())
    );
    assert_eq!(
        actual.file_type().is_symlink(),
        expected.file_type().is_symlink()
    );
    assert_eq!(actual.is_file(), expected.is_file());
    assert_eq!(actual.is_dir(), expected.is_dir());
    Ok(())
}

pub(super) fn publish(grant: &NativeGrant, receipt: &AppEvidence) -> TestResult {
    let bytes = serde_json::to_vec(receipt)?;
    assert!(bytes.len() <= RECEIPT_LIMIT);
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(FILE_MODE)
        .open(&grant.record.receipt_path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    let info = private_file(Path::new(&grant.record.receipt_path), &grant.runner_temp)?;
    same_file(&info, &file.metadata()?)?;
    let directory = fs::symlink_metadata(&grant.directory)?;
    same_file(&grant.directory_identity, &directory)?;
    Ok(())
}
