use super::{TestResult, native_lock, native_policy::NativeCredentials};
use std::{
    fs::{self, File, Metadata},
    io::Read,
    os::unix::fs::MetadataExt,
    path::PathBuf,
};

const OTHER_USER_PERMISSIONS: u32 = 0o077;

#[cfg(test)]
#[path = "native_paths_tests.rs"]
mod tests;

pub(super) struct PrivateDirectory {
    path: PathBuf,
    device: u64,
    inode: u64,
}

impl PrivateDirectory {
    pub fn check(credentials: &NativeCredentials) -> TestResult<Self> {
        let path = credentials
            .receipt_path
            .parent()
            .ok_or("receipt parent missing")?;
        let metadata = fs::symlink_metadata(path)?;
        let root = fs::canonicalize(&credentials.runner_temp)?;
        if !metadata.is_dir()
            || metadata.file_type().is_symlink()
            || metadata.mode() & OTHER_USER_PERMISSIONS != 0
            || metadata.uid() != fs::metadata(&root)?.uid()
            || fs::canonicalize(path)? != root.join(&credentials.session_token)
        {
            return Err("native receipt directory is not this private session".into());
        }
        let directory = Self {
            path: path.to_owned(),
            device: metadata.dev(),
            inode: metadata.ino(),
        };
        directory.verify(credentials)?;
        Ok(directory)
    }

    pub fn verify(&self, credentials: &NativeCredentials) -> TestResult {
        let metadata = fs::symlink_metadata(&self.path)?;
        if !metadata.is_dir()
            || metadata.file_type().is_symlink()
            || metadata.dev() != self.device
            || metadata.ino() != self.inode
            || metadata.mode() & OTHER_USER_PERMISSIONS != 0
        {
            return Err("native receipt directory changed".into());
        }
        if fs::read_dir(&self.path)?.next().transpose()?.is_some() {
            return Err("native receipt directory is not fresh".into());
        }
        match fs::symlink_metadata(&credentials.receipt_path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error.into()),
            Ok(_) => Err("native frame receipt already exists".into()),
        }
    }
}

pub(super) fn verify_lock(credentials: &NativeCredentials) -> TestResult {
    let before = fs::symlink_metadata(&credentials.lock_path)?;
    let root = fs::canonicalize(&credentials.runner_temp)?;
    let parent = credentials
        .lock_path
        .parent()
        .ok_or("lock parent missing")?;
    if !before.is_file()
        || before.file_type().is_symlink()
        || fs::canonicalize(parent)? != root
        || before.uid() != fs::metadata(root)?.uid()
    {
        return Err("native parent lock is not a regular session file".into());
    }
    let mut file = File::open(&credentials.lock_path)?;
    same_file(&before, &file.metadata()?)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    native_lock::validate(&bytes, credentials)?;
    same_file(&before, &fs::symlink_metadata(&credentials.lock_path)?)
}

fn same_file(expected: &Metadata, actual: &Metadata) -> TestResult {
    if actual.file_type().is_symlink()
        || !actual.is_file()
        || expected.dev() != actual.dev()
        || expected.ino() != actual.ino()
    {
        return Err("native parent lock was replaced".into());
    }
    Ok(())
}
