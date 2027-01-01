use super::{EXPECTED_COMMIT, FunctionalRunState, SEED, StorybookHost, TestResult, capture, fs};
use crate::root_runtime::FinishedRoot;
use katana_ui_core::native_ime_evidence::{
    EXPECTED_SCALARS, NativeImeEvidenceArtifact, NativeImeTranscript,
    NativeImeVerificationExpectations, NativeRunBinding, SCHEMA_VERSION,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, path::Path};
mod event_sequence;
mod glyph_pixels;
mod identity;
mod platform;

const REVISION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PREEDIT: &str = "\u{306b}";
const RUN: &str = "2";
const ATTEMPT: &str = "1";

#[test]
fn synthetic_matrix_joins_real_kuc_outputs_and_rejects_a_different_attempt() -> TestResult {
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
    identity::reject_mismatched_expected_run(&candidates, &index, &data)?;
    check_wrong_attempt(&candidates, &index, &data)?;
    check_wrong_pixels(&candidates, &index, data)
}

fn check_wrong_attempt(candidates: &Path, index: &Path, data: &Value) -> TestResult {
    let mut data = data.clone();
    let path = candidates.join("linux/os-transcript.json");
    let original = fs::read(&path)?;
    let mut transcript: Value = serde_json::from_slice(&original)?;
    transcript["attempt"] = json!("2");
    data["platforms"]["linux"]["os_transcript_sha256"] = json!(write_json(&path, &transcript)?);
    let rejection = verify(candidates, index, &data);
    fs::write(&path, original)?;
    let error = rejection.err().ok_or("wrong attempt passed")?;
    assert!(
        error
            .to_string()
            .contains("independent OS transcript binding mismatch")
    );
    Ok(())
}

fn check_wrong_pixels(candidates: &Path, index: &Path, mut data: Value) -> TestResult {
    let target = candidates.join("linux");
    let png = target.join("native-frame.png");
    let mut image = image::open(&png)?.into_rgba8();
    image.get_pixel_mut(0, 0).0[0] ^= 1;
    image.save(&png)?;
    let digest = hash(&fs::read(&png)?);
    let observation = target.join("window-observation.json");
    let mut window: Value = serde_json::from_slice(&fs::read(&observation)?)?;
    window["root"]["media"]["image_sha256"] = json!(&digest);
    let manifest_path = target.join("native-frame.manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&manifest_path)?)?;
    manifest["png_sha256"] = json!(&digest);
    data["platforms"]["linux"]["png_sha256"] = json!(digest);
    data["platforms"]["linux"]["window_observation_sha256"] =
        json!(write_json(&observation, &window)?);
    data["platforms"]["linux"]["manifest_sha256"] = json!(write_json(&manifest_path, &manifest)?);
    let error = verify(candidates, index, &data)
        .err()
        .ok_or("wrong pixels passed")?;
    assert!(
        error
            .to_string()
            .contains("observation and media hashes mismatch")
    );
    Ok(())
}

fn painted_fixture(path: &Path) -> Result<FinishedRoot, Box<dyn std::error::Error>> {
    fs::write(path.join("document.md"), format!("{SEED}{EXPECTED_COMMIT}"))?;
    let mut host = StorybookHost::functional_workspace(path)?;
    let context = egui::Context::default();
    context.enable_accesskit();
    let (root, _) = host.run_captured(&context, FunctionalRunState::input(), true, None)?;
    Ok(root)
}

fn write_platform(
    root: &FinishedRoot,
    path: &Path,
    platform: &str,
    counter: usize,
) -> Result<Value, Box<dyn std::error::Error>> {
    fs::create_dir(path)?;
    let media = capture(root, path, EXPECTED_COMMIT)?;
    let challenge = format!("{counter:064x}");
    let artifact = fictional_artifact(&media, platform, &challenge)?;
    let expectations = NativeImeVerificationExpectations {
        revision: REVISION.into(),
        platform: platform.into(),
        run_id: RUN.into(),
        challenge: challenge.clone(),
        producer_id: artifact.run.producer_id.clone(),
        runner_id: artifact.run.runner_id.clone(),
        attested_artifact_sha256: artifact.artifact_sha256.clone(),
    };
    let transcript = fictional_transcript(platform, &challenge);
    let window = fictional_window(&media, platform, &challenge);
    Ok(json!({
        "os_transcript_sha256":write_json(&path.join("os-transcript.json"), &transcript)?,
        "window_observation_sha256":write_json(&path.join("window-observation.json"), &window)?,
        "kuc_artifact_sha256":write_json(&path.join("native-ime-evidence-artifact.json"), &artifact)?,
        "kuc_expectations_sha256":write_json(&path.join("native-ime-verification-expectations.json"), &expectations)?,
        "png_sha256":hash(&fs::read(path.join("native-frame.png"))?),
        "manifest_sha256":hash(&fs::read(path.join("native-frame.manifest.json"))?),
    }))
}

fn fictional_artifact(
    media: &super::super::FrameEvidence,
    platform: &str,
    challenge: &str,
) -> Result<NativeImeEvidenceArtifact, serde_json::Error> {
    NativeImeEvidenceArtifact {
        schema_version: SCHEMA_VERSION.into(),
        revision: REVISION.into(),
        platform: platform.into(),
        run: fictional_run_binding(challenge),
        ime: NativeImeTranscript {
            preedit: PREEDIT.into(),
            commit: EXPECTED_COMMIT.into(),
            preedit_sequence: 1,
            commit_sequence: 2,
        },
        scalar_sequence: EXPECTED_SCALARS.to_vec(),
        rgba_crop: media.observation.crop.clone(),
        observations: media.observation.hashes.clone(),
        frame_observations: media.observation.measurement.clone(),
        artifact_sha256: String::new(),
    }
    .seal()
}

fn fictional_run_binding(challenge: &str) -> NativeRunBinding {
    NativeRunBinding {
        run_id: RUN.into(),
        challenge: challenge.into(),
        producer_id: "fixture".into(),
        runner_id: "fixture".into(),
        input_method: "fixture".into(),
        origin: "os-native".into(),
    }
}

fn fictional_transcript(platform: &str, challenge: &str) -> Value {
    json!({"platform":platform,"checkout_sha":REVISION,"run_id":RUN,"attempt":ATTEMPT,"launch_challenge":challenge,
        "observed_app_pid":1,"input_method":"fixture","input_origins":["os-native"],"events":[
        {"sequence":1,"kind":"preedit","text":PREEDIT},{"sequence":2,"kind":"commit","text":EXPECTED_COMMIT}]})
}

fn fictional_window(media: &super::super::FrameEvidence, platform: &str, challenge: &str) -> Value {
    json!({"schema":"kle-native-window-observation-v1","platform":platform,"process_id":1,
        "launch_challenge":challenge,"frame":2,"root":media,
        "input":{"saw_preedit":true,"committed":EXPECTED_COMMIT,"batches":[
            {"frame":1,"events":[{"type":"preedit","text":PREEDIT}]},
            {"frame":2,"events":[{"type":"commit","text":EXPECTED_COMMIT}]}]}})
}

fn verify(directory: &Path, index: &Path, data: &Value) -> TestResult {
    identity::verify_run(directory, index, data, [REVISION, RUN, ATTEMPT])
}

fn write_json(
    path: &Path,
    value: &impl serde::Serialize,
) -> Result<String, Box<dyn std::error::Error>> {
    let bytes = serde_json::to_vec(value)?;
    fs::write(path, &bytes)?;
    Ok(hash(&bytes))
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
