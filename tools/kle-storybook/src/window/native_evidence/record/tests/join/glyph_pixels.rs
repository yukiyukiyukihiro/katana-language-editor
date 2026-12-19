use super::{
    ATTEMPT, REVISION, RUN, TestResult, Value, fs, json, painted_fixture, verify, write_json,
    write_platform,
};
use katana_ui_core::native_ime_evidence::NativeImeEvidenceArtifact;
use std::path::Path;

#[test]
fn rejects_resealed_control_crop_that_does_not_match_root_png() -> TestResult {
    let workspace = tempfile::tempdir()?;
    let root = painted_fixture(workspace.path())?;
    let directory = tempfile::tempdir()?;
    let candidates = directory.path().join("candidates");
    fs::create_dir(&candidates)?;
    let index = directory.path().join("external-test-index.json");
    let mut data = test_index();
    for (counter, platform) in ["macos", "windows", "linux"].into_iter().enumerate() {
        data["platforms"][platform] =
            write_platform(&root, &candidates.join(platform), platform, counter)?;
    }
    mutate_control_crop(&candidates.join("linux"), &mut data)?;
    let error = verify(&candidates, &index, &data)
        .err()
        .ok_or("resealed mismatched glyph crop passed")?;
    assert!(
        error
            .to_string()
            .contains("glyph crop does not match root PNG")
    );
    Ok(())
}

fn mutate_control_crop(path: &Path, data: &mut Value) -> TestResult {
    let artifact_path = path.join("native-ime-evidence-artifact.json");
    let mut artifact: NativeImeEvidenceArtifact =
        serde_json::from_slice(&fs::read(&artifact_path)?)?;
    let pixel = artifact
        .rgba_crop
        .control_pixels
        .iter_mut()
        .find(|pixel| pixel[3] > 0)
        .ok_or("control crop has no nonzero-alpha pixel")?;
    pixel[3] ^= 1;
    artifact.rgba_crop = artifact.rgba_crop.seal()?;
    artifact = artifact.seal()?;
    let artifact_digest = write_json(&artifact_path, &artifact)?;
    let expectations_path = path.join("native-ime-verification-expectations.json");
    let mut expectations: Value = serde_json::from_slice(&fs::read(&expectations_path)?)?;
    expectations["attested_artifact_sha256"] = json!(artifact.artifact_sha256);
    data["platforms"]["linux"]["kuc_artifact_sha256"] = json!(artifact_digest);
    data["platforms"]["linux"]["kuc_expectations_sha256"] =
        json!(write_json(&expectations_path, &expectations)?);
    let window_path = path.join("window-observation.json");
    let mut window: Value = serde_json::from_slice(&fs::read(&window_path)?)?;
    window["root"]["observation"]["crop"] = serde_json::to_value(&artifact.rgba_crop)?;
    data["platforms"]["linux"]["window_observation_sha256"] =
        json!(write_json(&window_path, &window)?);
    Ok(())
}

fn test_index() -> Value {
    json!({"schema":"kle-native-ime-trusted-index-v1","checkout_sha":REVISION,
        "run_id":RUN,"attempt":ATTEMPT,"platforms":{}})
}
