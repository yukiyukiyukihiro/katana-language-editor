use super::{ATTEMPT, REVISION, RUN, TestResult, painted_fixture, write_platform};
use serde_json::{Value, json};
use std::{ffi::OsString, path::Path};

const MARKER: &str = "KLE_NATIVE_IME_PROVENANCE_V1=";
const SCHEMA: &str = "kle-native-ime-platform-provenance-v1";

#[test]
fn synthetic_platform_verification_emits_exact_provenance_and_rejects_attempt() -> TestResult {
    let workspace = tempfile::tempdir()?;
    let root = painted_fixture(workspace.path())?;
    let candidates = tempfile::tempdir()?;
    let platform = std::env::consts::OS;
    let directory = candidates.path().join(platform);
    let files = write_platform(&root, &directory, platform, 0)?;

    let output = verify(&directory, platform, REVISION, RUN, ATTEMPT)?;
    assert_eq!(output, expected_marker(platform, &files)?);
    assert!(output.starts_with(MARKER));
    assert!(!output.contains("os-native"));

    let error = verify(&directory, platform, REVISION, RUN, "2")
        .err()
        .ok_or("a different attempt was accepted")?;
    assert!(
        error
            .to_string()
            .contains("independent OS transcript binding mismatch")
    );
    reject_wrong_platform(&directory, platform)
}

fn reject_wrong_platform(directory: &Path, platform: &str) -> TestResult {
    let wrong_platform = ["macos", "windows", "linux"]
        .into_iter()
        .find(|candidate| *candidate != platform)
        .ok_or("no alternate platform available")?;
    let error = verify(directory, wrong_platform, REVISION, RUN, ATTEMPT)
        .err()
        .ok_or("a different physical platform was accepted")?;
    assert!(
        error
            .to_string()
            .contains("native IME producer platform does not match this OS")
    );
    Ok(())
}

fn verify(
    directory: &Path,
    platform: &str,
    checkout_sha: &str,
    run_id: &str,
    attempt: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    crate::native_ime_join::NativeImeJoin::verify_platform([
        directory.as_os_str().to_owned(),
        OsString::from(platform),
        OsString::from(checkout_sha),
        OsString::from(run_id),
        OsString::from(attempt),
    ])
}

fn expected_marker(platform: &str, files: &Value) -> Result<String, serde_json::Error> {
    Ok(format!(
        "{MARKER}{}",
        serde_json::to_string(&json!({
            "attempt": ATTEMPT,
            "checkout_sha": REVISION,
            "files": files,
            "platform": platform,
            "run_id": RUN,
            "schema": SCHEMA,
        }))?
    ))
}
