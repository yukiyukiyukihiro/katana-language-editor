use super::checks::{basename, check_events, png_pixels};
use super::io::{exact_entries, invalid, lowercase_hex, read_verified, read_verified_json};
use super::schema::{
    ArtifactManifest, ExpectedPlatform, OsTranscript, TrustedIndex, WindowObservation,
};
use super::{
    INDEX_SCHEMA, KUC_ARTIFACT, KUC_EXPECTATIONS, MANIFEST, PLATFORMS, PNG, TRANSCRIPT, WINDOW,
    WINDOW_SCHEMA,
};
use katana_ui_core::native_ime_evidence::{
    NativeImeEvidenceArtifact, NativeImeVerificationExpectations,
};
use std::{
    error::Error,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

const PLATFORM_FILES: [&str; 6] = [
    TRANSCRIPT,
    WINDOW,
    KUC_ARTIFACT,
    KUC_EXPECTATIONS,
    PNG,
    MANIFEST,
];
const CHECKOUT_HEX_LENGTH: usize = 40;
const HASH_HEX_LENGTH: usize = 64;

pub(crate) struct NativeImeJoin;

impl NativeImeJoin {
    pub(crate) fn verify(args: impl IntoIterator<Item = OsString>) -> Result<(), Box<dyn Error>> {
        let mut args = args.into_iter();
        let [Some(directory), Some(index), Some(digest), None] =
            [args.next(), args.next(), args.next(), args.next()]
        else {
            return Err(invalid("expected exactly DIRECTORY INDEX SHA256").into());
        };
        let path = PathBuf::from(directory);
        let index = PathBuf::from(index);
        let digest = digest
            .into_string()
            .map_err(|_| invalid("SHA-256 is not UTF-8"))?;
        if fs::canonicalize(&index)?.starts_with(fs::canonicalize(&path)?) {
            return Err(invalid("trusted index must be external to the candidate").into());
        }
        let index: TrustedIndex = read_verified_json(&index, &digest)?;
        verify_index(&path, &index)
    }
}

fn verify_index(path: &Path, index: &TrustedIndex) -> Result<(), Box<dyn Error>> {
    if index.schema != INDEX_SCHEMA
        || !lowercase_hex(&index.checkout_sha, CHECKOUT_HEX_LENGTH)
        || !positive_decimal(&index.run_id)
        || !positive_decimal(&index.attempt)
    {
        return Err(invalid("invalid trusted index identity").into());
    }
    exact_entries(path, &PLATFORMS, true)?;
    let mut challenges = std::collections::BTreeSet::new();
    for (platform, expected) in [
        ("macos", &index.platforms.macos),
        ("windows", &index.platforms.windows),
        ("linux", &index.platforms.linux),
    ] {
        let challenge = verify_platform(&path.join(platform), platform, index, expected)?;
        if !challenges.insert(challenge) {
            return Err(invalid("launch challenge was reused across OSes").into());
        }
    }
    Ok(())
}

fn positive_decimal(value: &str) -> bool {
    !value.starts_with('0')
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<u64>().is_ok_and(|number| number > 0)
}

fn verify_platform(
    path: &Path,
    platform: &str,
    index: &TrustedIndex,
    expected: &ExpectedPlatform,
) -> Result<String, Box<dyn Error>> {
    exact_entries(path, &PLATFORM_FILES, false)?;
    let transcript: OsTranscript =
        read_verified_json(&path.join(TRANSCRIPT), &expected.os_transcript_sha256)?;
    let window: WindowObservation =
        read_verified_json(&path.join(WINDOW), &expected.window_observation_sha256)?;
    verify_window(index, platform, &transcript, &window)?;
    let artifact: NativeImeEvidenceArtifact =
        read_verified_json(&path.join(KUC_ARTIFACT), &expected.kuc_artifact_sha256)?;
    let expectations: NativeImeVerificationExpectations = read_verified_json(
        &path.join(KUC_EXPECTATIONS),
        &expected.kuc_expectations_sha256,
    )?;
    artifact.verify(&expectations)?;
    verify_kuc(&artifact, &transcript, &window)?;
    let png = read_verified(&path.join(PNG), &expected.png_sha256)?;
    let manifest = read_verified_json(&path.join(MANIFEST), &expected.manifest_sha256)?;
    verify_media(&png, &manifest, &window, &expected.png_sha256)?;
    Ok(transcript.launch_challenge)
}

pub(super) fn verify_window(
    index: &TrustedIndex,
    platform: &str,
    transcript: &OsTranscript,
    window: &WindowObservation,
) -> Result<(), Box<dyn Error>> {
    if transcript.checkout_sha != index.checkout_sha
        || transcript.run_id != index.run_id
        || transcript.attempt != index.attempt
        || transcript.platform != platform
        || transcript.observed_app_pid == 0
        || transcript.input_method.trim().is_empty()
        || transcript.input_origins != ["os-native"]
        || !lowercase_hex(&transcript.launch_challenge, HASH_HEX_LENGTH)
    {
        return Err(invalid("independent OS transcript binding mismatch").into());
    }
    if window.schema != WINDOW_SCHEMA
        || window.platform != platform
        || window.process_id != transcript.observed_app_pid
        || window.launch_challenge != transcript.launch_challenge
        || window.root.observation.kuc_frame_serial == 0
    {
        return Err(invalid("window observation binding mismatch").into());
    }
    if check_events(&window.input, &transcript.events)? != window.frame {
        return Err(invalid("window frame is not the last commit batch").into());
    }
    Ok(())
}

fn verify_kuc(
    artifact: &NativeImeEvidenceArtifact,
    transcript: &OsTranscript,
    window: &WindowObservation,
) -> Result<(), Box<dyn Error>> {
    let observed = &window.root.observation;
    let preedit = transcript
        .events
        .iter()
        .rev()
        .find(|event| event.kind == "preedit");
    if artifact.platform != transcript.platform
        || artifact.revision != transcript.checkout_sha
        || artifact.run.run_id != transcript.run_id
        || artifact.run.challenge != transcript.launch_challenge
        || artifact.run.input_method != transcript.input_method
        || artifact.run.origin != "os-native"
        || artifact.frame_observations != observed.measurement
        || artifact.rgba_crop != observed.crop
        || artifact.observations != observed.hashes
        || artifact.ime.commit != window.input.committed
        || preedit.map(|event| event.text.as_str()) != Some(artifact.ime.preedit.as_str())
    {
        return Err(invalid("KUC observation or transcript mismatch").into());
    }
    Ok(())
}

fn verify_media(
    png: &[u8],
    manifest: &ArtifactManifest,
    window: &WindowObservation,
    digest: &str,
) -> Result<(), Box<dyn Error>> {
    let pixels = png_pixels(png)?;
    let media = &window.root.media;
    let observed = &window.root.observation;
    if manifest.png_sha256 != media.image_sha256
        || manifest.png_sha256 != digest
        || basename(&manifest.png_path) != PNG
        || media.image_path != PNG
        || media.manifest_path != MANIFEST
        || manifest.width != pixels.width
        || manifest.height != pixels.height
        || manifest.pixel_hash != pixels.sha256
        || observed.hashes.root_sha256 != manifest.pixel_hash
        || observed.kuc_root_digest != manifest.root_record_hash
        || media.pixel_sha256 != manifest.pixel_hash
    {
        return Err(invalid("KUC observation and media hashes mismatch").into());
    }
    Ok(())
}
