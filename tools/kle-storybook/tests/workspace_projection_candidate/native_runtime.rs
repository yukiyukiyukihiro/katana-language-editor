use super::{
    TestResult,
    native_frames::{FrameEvidence, FramesReceipt},
    native_paths::{PrivateDirectory, verify_lock},
    native_policy::{ENV_KEYS, NativeCredentials, validate},
};
use std::{collections::BTreeMap, fs::OpenOptions, os::unix::fs::OpenOptionsExt, process::Command};

const RECEIPT_MODE: u32 = 0o600;

pub(super) struct NativeLease {
    pub credentials: NativeCredentials,
    directory: PrivateDirectory,
}

impl NativeLease {
    pub fn qualify() -> TestResult<Self> {
        let env = actual_environment()?;
        let checkout = actual_checkout()?;
        let credentials = validate(&env, &checkout, std::env::consts::OS)?;
        verify_lock(&credentials)?;
        let directory = PrivateDirectory::check(&credentials)?;
        Ok(Self {
            credentials,
            directory,
        })
    }

    pub fn verify(&self) -> TestResult {
        verify_lock(&self.credentials)?;
        self.directory.verify(&self.credentials)
    }

    pub fn publish(&self, frames: &[FrameEvidence; 2]) -> TestResult {
        let receipt = FramesReceipt::checked(frames)?;
        self.verify()?;
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(RECEIPT_MODE)
            .open(&self.credentials.receipt_path)?;
        serde_json::to_writer(&file, &receipt)?;
        file.sync_all()?;
        Ok(())
    }
}

fn actual_environment() -> TestResult<BTreeMap<String, String>> {
    ENV_KEYS
        .into_iter()
        .map(|key| {
            let value =
                std::env::var(key).map_err(|_| format!("missing native qualification {key}"))?;
            Ok((key.to_owned(), value))
        })
        .collect()
}

fn actual_checkout() -> TestResult<String> {
    let output = Command::new("/usr/bin/git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    if !output.status.success() {
        return Err("could not verify actual checkout SHA".into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
