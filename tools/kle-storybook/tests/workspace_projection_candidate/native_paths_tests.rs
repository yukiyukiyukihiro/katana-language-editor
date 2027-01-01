use super::super::{
    TestResult,
    native_policy::{LOCK_LEAF, LOCK_SCHEMA, NATIVE_QNAME, NativeCredentials, RECEIPT_LEAF},
};
use super::{PrivateDirectory, verify_lock};
use serde_json::json;
use std::{
    fs::{self, DirBuilder, Permissions},
    os::unix::fs::{DirBuilderExt, PermissionsExt, symlink},
};

const PRIVATE_MODE: u32 = 0o700;
const NONPRIVATE_MODE: u32 = 0o755;
const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

struct FsCase {
    credentials: NativeCredentials,
    _root: tempfile::TempDir,
}

impl FsCase {
    fn new() -> TestResult<Self> {
        let root = tempfile::tempdir()?;
        let directory = root.path().join("session-nonce");
        DirBuilder::new().mode(PRIVATE_MODE).create(&directory)?;
        let credentials = NativeCredentials {
            run_id: 1,
            run_attempt: 1,
            checkout_sha: SHA.into(),
            runner_temp: root.path().to_owned(),
            lock_path: root.path().join(LOCK_LEAF),
            receipt_path: directory.join(RECEIPT_LEAF),
            session_token: "session-nonce".into(),
        };
        let lock = json!({"schema":LOCK_SCHEMA,"session_token":credentials.session_token,
            "checkout_sha":credentials.checkout_sha,"run_id":credentials.run_id,
            "run_attempt":credentials.run_attempt,"test_id":NATIVE_QNAME,"receipt_path":credentials.receipt_path});
        fs::write(&credentials.lock_path, serde_json::to_vec(&lock)?)?;
        Ok(Self {
            credentials,
            _root: root,
        })
    }
}

#[test]
fn d2_native_paths_rejects_nonprivate_or_nonfresh_directory() -> TestResult {
    let case = FsCase::new()?;
    let c = &case.credentials;
    assert!(verify_lock(c).is_ok());
    assert!(PrivateDirectory::check(c).is_ok());
    let parent = c.receipt_path.parent().ok_or("receipt parent")?;
    fs::set_permissions(parent, Permissions::from_mode(NONPRIVATE_MODE))?;
    assert!(PrivateDirectory::check(c).is_err());
    fs::set_permissions(parent, Permissions::from_mode(PRIVATE_MODE))?;
    fs::write(&c.receipt_path, b"existing")?;
    assert!(PrivateDirectory::check(c).is_err());
    Ok(())
}

#[test]
fn d2_native_paths_rejects_symlink_lock_and_stale_invocation() -> TestResult {
    let case = FsCase::new()?;
    let mut wrong = case.credentials.clone();
    wrong.run_attempt += 1;
    assert!(verify_lock(&wrong).is_err());
    let target = case.credentials.runner_temp.join("owned-lock.json");
    fs::rename(&case.credentials.lock_path, &target)?;
    symlink(target, &case.credentials.lock_path)?;
    assert!(verify_lock(&case.credentials).is_err());
    Ok(())
}

#[test]
fn d2_native_paths_rejects_replaced_directory_identity() -> TestResult {
    let case = FsCase::new()?;
    let c = &case.credentials;
    let checked = PrivateDirectory::check(c)?;
    let parent = c.receipt_path.parent().ok_or("receipt parent")?;
    fs::rename(parent, c.runner_temp.join("old-session"))?;
    DirBuilder::new().mode(PRIVATE_MODE).create(parent)?;
    assert!(checked.verify(c).is_err());
    Ok(())
}
