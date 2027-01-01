use super::checks::{basename, check_events, png_pixels};
use super::glyph_pixels::verify_glyph_pixels;
use super::invocation::ExpectedIdentity;
use super::io::{exact_entries, invalid, lowercase_hex};
use super::platform_files::PlatformFiles;
use super::schema::{ArtifactManifest, OsTranscript, TrustedIndex, WindowObservation};
use super::{INDEX_SCHEMA, MANIFEST, PLATFORMS, PNG, WINDOW_SCHEMA};
use katana_ui_core::native_ime_evidence::{
    NativeImeEvidenceArtifact, NativeImeVerificationExpectations,
};
use std::{error::Error, path::Path};

const HASH_HEX_LENGTH: usize = 64;

pub(super) fn verify_index(
    path: &Path,
    index: &TrustedIndex,
    expected: &ExpectedIdentity,
) -> Result<(), Box<dyn Error>> {
    validate_index_identity(index, expected)?;
    exact_entries(path, &PLATFORMS, true)?;
    let mut challenges = std::collections::BTreeSet::new();
    for (platform, hashes) in [
        ("macos", &index.platforms.macos),
        ("windows", &index.platforms.windows),
        ("linux", &index.platforms.linux),
    ] {
        let files = PlatformFiles::read(&path.join(platform), Some(hashes))?;
        let challenge = verify_platform(&files, platform, expected)?;
        if !challenges.insert(challenge) {
            return Err(invalid("launch challenge was reused across OSes").into());
        }
    }
    Ok(())
}

fn validate_index_identity(
    index: &TrustedIndex,
    expected: &ExpectedIdentity,
) -> Result<(), Box<dyn Error>> {
    if index.schema != INDEX_SCHEMA
        || !super::invocation::valid_identity(&index.checkout_sha, &index.run_id, &index.attempt)
    {
        return Err(invalid("invalid trusted index identity").into());
    }
    if index.checkout_sha != expected.checkout_sha
        || index.run_id != expected.run_id
        || index.attempt != expected.attempt
    {
        return Err(invalid("trusted index does not match the expected run identity").into());
    }
    Ok(())
}

pub(super) fn verify_platform(
    files: &PlatformFiles,
    platform: &str,
    expected: &ExpectedIdentity,
) -> Result<String, Box<dyn Error>> {
    let transcript: OsTranscript = files.transcript.json()?;
    let window: WindowObservation = files.window.json()?;
    verify_window(expected, platform, &transcript, &window)?;
    let artifact: NativeImeEvidenceArtifact = files.artifact.json()?;
    let expectations: NativeImeVerificationExpectations = files.expectations.json()?;
    artifact.verify(&expectations)?;
    verify_kuc(&artifact, &transcript, &window)?;
    let manifest: ArtifactManifest = files.manifest.json()?;
    verify_media(&files.png.bytes, &manifest, &window, &files.png.digest)?;
    Ok(transcript.launch_challenge)
}

fn verify_window(
    expected: &ExpectedIdentity,
    platform: &str,
    transcript: &OsTranscript,
    window: &WindowObservation,
) -> Result<(), Box<dyn Error>> {
    if transcript.checkout_sha != expected.checkout_sha
        || transcript.run_id != expected.run_id
        || transcript.attempt != expected.attempt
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
    {
        return Err(invalid("KUC observation or transcript mismatch").into());
    }
    verify_ime_sequence(artifact, transcript)?;
    Ok(())
}

fn verify_ime_sequence(
    artifact: &NativeImeEvidenceArtifact,
    transcript: &OsTranscript,
) -> std::io::Result<()> {
    let preedit = transcript
        .events
        .iter()
        .rev()
        .find(|event| event.kind == "preedit");
    let final_commit = transcript
        .events
        .last()
        .filter(|event| event.kind == "commit");
    if preedit.map(|event| event.text.as_str()) != Some(artifact.ime.preedit.as_str())
        || preedit.map(|event| event.sequence) != Some(artifact.ime.preedit_sequence)
        || final_commit.map(|event| event.sequence) != Some(artifact.ime.commit_sequence)
    {
        return Err(invalid(
            "KUC IME event sequence does not match OS transcript",
        ));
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
        || manifest.width != pixels.rgba.width()
        || manifest.height != pixels.rgba.height()
        || manifest.pixel_hash != pixels.sha256
        || observed.hashes.root_sha256 != manifest.pixel_hash
        || observed.kuc_root_digest != manifest.root_record_hash
        || media.pixel_sha256 != manifest.pixel_hash
    {
        return Err(invalid("KUC observation and media hashes mismatch").into());
    }
    verify_glyph_pixels(&pixels.rgba, observed)?;
    Ok(())
}
