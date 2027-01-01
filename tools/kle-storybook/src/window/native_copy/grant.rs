use super::{TEST_ID, TestResult, grant_fs, native_clipboard, receipt::AppEvidence};
use serde::Deserialize;
use std::{env, fs::Metadata, path::PathBuf, process::Command};

const LOCK_SCHEMA: &str = "kle.d3.app-native-copy.lock.v1";
const LOCK_LEAF: &str = "kle-d2-native-clipboard.lock";
const RECEIPT_LEAF: &str = "frames.json";
const SHA_LENGTH: usize = 40;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LockRecord {
    pub(super) schema: String,
    pub(super) session_token: String,
    pub(super) checkout_sha: String,
    pub(super) run_id: u64,
    pub(super) run_attempt: u64,
    pub(super) test_id: String,
    pub(super) receipt_path: String,
}

pub(super) struct NativeGrant {
    pub(super) runner_temp: PathBuf,
    pub(super) record: LockRecord,
    pub(super) lock_path: PathBuf,
    pub(super) directory: PathBuf,
    pub(super) lock_identity: Metadata,
    pub(super) directory_identity: Metadata,
}

impl NativeGrant {
    pub(super) fn qualify() -> TestResult<Self> {
        validate_environment()?;
        let expected = value("KLE_D2_NATIVE_EXPECTED_SHA")?;
        assert_eq!(actual_checkout()?, expected);
        let root = grant_fs::canonical_root(value("RUNNER_TEMP")?)?;
        let token = value("KLE_D2_NATIVE_SESSION_TOKEN")?;
        validate_token(&token)?;
        let directory = root.join(&token);
        let lock_path = root.join(LOCK_LEAF);
        assert_eq!(PathBuf::from(value("KLE_D2_NATIVE_LOCK_PATH")?), lock_path);
        let record = expected_record(expected, token, &directory)?;
        let lock_identity = grant_fs::private_file(&lock_path, &root)?;
        let directory_identity = grant_fs::private_directory(&directory, &root)?;
        let grant = Self {
            runner_temp: root,
            record,
            lock_path,
            directory,
            lock_identity,
            directory_identity,
        };
        grant.verify()?;
        Ok(grant)
    }

    pub(super) fn verify(&self) -> TestResult {
        grant_fs::verify(self)?;
        let actual = grant_fs::lock_record(self)?;
        assert_eq!(actual.schema, LOCK_SCHEMA);
        assert_eq!(actual.test_id, TEST_ID);
        assert_eq!(actual.checkout_sha, self.record.checkout_sha);
        assert_eq!(actual.run_id, self.record.run_id);
        assert_eq!(actual.run_attempt, self.record.run_attempt);
        assert_eq!(actual.session_token, self.record.session_token);
        assert_eq!(actual.receipt_path, self.record.receipt_path);
        Ok(())
    }

    pub(super) fn seed(&self, index: usize) -> TestResult<bool> {
        self.verify()?;
        let r = &self.record;
        let sentinel = format!(
            "kle-d07:{}:{}:{}:{index}",
            r.run_id, r.run_attempt, r.session_token
        );
        assert_ne!(sentinel, super::TEXT);
        let verified = native_clipboard::seed(sentinel.as_bytes())?;
        assert!(
            verified,
            "native sentinel mismatch; clipboard bytes redacted"
        );
        Ok(verified)
    }

    pub(super) fn readback(&self, expected: &[u8]) -> TestResult<bool> {
        self.verify()?;
        let verified = native_clipboard::matches(expected)?;
        assert!(verified, "native Copy mismatch; clipboard bytes redacted");
        Ok(verified)
    }

    pub(super) fn publish(&self, receipt: &AppEvidence) -> TestResult {
        assert_eq!(actual_checkout()?, self.record.checkout_sha);
        self.verify()?;
        grant_fs::publish(self, receipt)
    }
}

fn value(key: &str) -> TestResult<String> {
    Ok(env::var(key).map_err(|_| format!("missing native qualification {key}"))?)
}

fn positive(key: &str) -> TestResult<u64> {
    let text = value(key)?;
    assert!(!text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit()));
    let number: u64 = text.parse()?;
    assert!(number > 0);
    Ok(number)
}

fn validate_environment() -> TestResult {
    let repository = env!("CARGO_PKG_REPOSITORY")
        .strip_prefix("https://github.com/")
        .ok_or("expected a GitHub repository URL")?;
    assert_eq!(std::env::consts::OS, "macos");
    for (key, expected) in [
        ("GITHUB_ACTIONS", "true"),
        ("GITHUB_REPOSITORY", repository),
        ("RUNNER_OS", "macOS"),
        ("RUNNER_ENVIRONMENT", "github-hosted"),
        ("KLE_D2_NATIVE_ISOLATED", "1"),
        ("KLE_D2_NATIVE_RUNNER_OS", "macOS"),
        ("KLE_D2_NATIVE_RUNNER_ENVIRONMENT", "github-hosted"),
        ("KLE_D2_NATIVE_STEP", "native-copy"),
    ] {
        assert_eq!(value(key)?, expected);
    }
    let sha = value("KLE_D2_NATIVE_EXPECTED_SHA")?;
    assert_eq!(sha.len(), SHA_LENGTH);
    assert!(
        sha.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    );
    Ok(())
}

fn expected_record(
    sha: String,
    token: String,
    directory: &std::path::Path,
) -> TestResult<LockRecord> {
    let receipt = directory.join(RECEIPT_LEAF);
    assert_eq!(
        PathBuf::from(value("KLE_D2_NATIVE_FRAME_RECEIPT")?),
        receipt
    );
    Ok(LockRecord {
        schema: LOCK_SCHEMA.into(),
        session_token: token,
        checkout_sha: sha,
        run_id: positive("GITHUB_RUN_ID")?,
        run_attempt: positive("GITHUB_RUN_ATTEMPT")?,
        test_id: TEST_ID.into(),
        receipt_path: receipt.to_str().ok_or("UTF-8 receipt")?.into(),
    })
}

fn validate_token(token: &str) -> TestResult {
    assert!(!token.is_empty());
    assert!(
        token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    );
    Ok(())
}

#[cfg(test)]
fn actual_checkout() -> TestResult<String> {
    let output = Command::new("/usr/bin/git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(output.status.success(), "actual checkout unavailable");
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
