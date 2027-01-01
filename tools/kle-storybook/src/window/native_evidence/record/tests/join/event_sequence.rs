use super::{
    ATTEMPT, NativeImeEvidenceArtifact, REVISION, RUN, TestResult, Value, fs, json,
    painted_fixture, verify, write_json, write_platform,
};
use std::path::Path;

#[test]
fn rejects_resealed_kuc_sequence_mismatch_with_intact_rendered_png() -> TestResult {
    let workspace = tempfile::tempdir()?;
    let root = painted_fixture(workspace.path())?;
    let directory = tempfile::tempdir()?;
    let candidates = directory.path().join("candidates");
    fs::create_dir(&candidates)?;
    let index = directory.path().join("external-test-index.json");
    let mut data = json!({"schema":"kle-native-ime-trusted-index-v1", "checkout_sha":REVISION,
        "run_id":RUN,"attempt":ATTEMPT,"platforms":{}});
    for (counter, platform) in ["macos", "windows", "linux"].into_iter().enumerate() {
        data["platforms"][platform] =
            write_platform(&root, &candidates.join(platform), platform, counter)?;
    }
    verify(&candidates, &index, &data)?;

    let target = candidates.join("linux");
    let transcript_path = target.join("os-transcript.json");
    let transcript_before = fs::read(&transcript_path)?;
    reseal_kuc_sequences(&target, &mut data)?;
    let error = verify(&candidates, &index, &data)
        .err()
        .ok_or("mismatched KUC IME sequence passed")?;
    assert_eq!(fs::read(&transcript_path)?, transcript_before);
    assert!(
        error
            .to_string()
            .contains("KUC IME event sequence does not match OS transcript")
    );
    Ok(())
}

fn reseal_kuc_sequences(target: &Path, data: &mut Value) -> TestResult {
    let artifact_path = target.join("native-ime-evidence-artifact.json");
    let mut artifact: NativeImeEvidenceArtifact =
        serde_json::from_slice(&fs::read(&artifact_path)?)?;
    artifact.ime.preedit_sequence = 5;
    artifact.ime.commit_sequence = 6;
    let artifact = artifact.seal()?;
    let artifact_digest = write_json(&artifact_path, &artifact)?;
    let expectations_path = target.join("native-ime-verification-expectations.json");
    let mut expectations: Value = serde_json::from_slice(&fs::read(&expectations_path)?)?;
    expectations["attested_artifact_sha256"] = json!(artifact.artifact_sha256);
    data["platforms"]["linux"]["kuc_artifact_sha256"] = json!(artifact_digest);
    data["platforms"]["linux"]["kuc_expectations_sha256"] =
        json!(write_json(&expectations_path, &expectations)?);

    Ok(())
}
