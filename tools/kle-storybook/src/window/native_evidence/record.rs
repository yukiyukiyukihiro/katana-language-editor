use super::{EXPECTED_COMMIT, SEED};
use crate::root_runtime::FinishedRoot;
use katana_ui_core::{
    egui::FullRootArtifactWriter,
    native_ime_evidence::{NativeFrameObservations, NativeObservationHashes, RgbaCropObservation},
};
use serde::Serialize;
use std::{error::Error, path::Path};

const STAR: &str = "\u{2b50}\u{fe0f}";
const END: usize = SEED.len() + EXPECTED_COMMIT.len();
const STAR_RANGE: (usize, usize) = (END - STAR.len(), END);
const CONTROL_RANGE: (usize, usize) = (0, SEED.len());
const COMMITTED_RANGE: (usize, usize) = (SEED.len(), END);
const STAGE_ID: &str = "native-frame";

#[cfg(test)]
mod tests;

#[derive(Debug, Serialize)]
pub(super) struct FrameEvidence {
    observation: RootObservation,
    media: MediaEvidence,
}

#[derive(Debug, Serialize)]
struct RootObservation {
    measurement: NativeFrameObservations,
    crop: RgbaCropObservation,
    hashes: NativeObservationHashes,
    kuc_root_digest: String,
    kuc_frame_serial: u64,
}

#[derive(Debug, Serialize)]
struct MediaEvidence {
    image_path: String,
    manifest_path: String,
    image_sha256: String,
    pixel_sha256: String,
}

pub(super) fn capture(
    root: &FinishedRoot,
    output: &Path,
    committed: &str,
) -> Result<FrameEvidence, Box<dyn Error>> {
    if committed != EXPECTED_COMMIT {
        return Err(format!(
            "native commit transcript must be {EXPECTED_COMMIT:?}, got {committed:?}"
        )
        .into());
    }

    let observation = observe_root(root)?;
    let media = write_media(root, output, &observation.kuc_root_digest)?;
    Ok(FrameEvidence { observation, media })
}

fn observe_root(root: &FinishedRoot) -> Result<RootObservation, Box<dyn Error>> {
    validate_frame_binding(root)?;
    let forwarding = root.receipt.forwarding_receipt();
    let record = root.closed.record();
    let star = root.closed.observe_unicode(STAR_RANGE)?;
    let control = root.closed.observe_unicode(CONTROL_RANGE)?;
    let (measurement, crop, hashes) =
        star.native_observations(&control, forwarding, COMMITTED_RANGE)?;
    if measurement.final_text.strip_prefix(SEED) != Some(EXPECTED_COMMIT)
        || measurement.committed_text != EXPECTED_COMMIT
        || hashes.root_id != record.identity()
        || hashes.frame_id.is_empty()
        || !crop.has_colored_pixels
        || crop.pixels == crop.control_pixels
    {
        return Err("KUC native observation does not match the fixed fixture".into());
    }
    Ok(RootObservation {
        measurement,
        crop,
        hashes,
        kuc_root_digest: record.record_hash().to_owned(),
        kuc_frame_serial: forwarding.frame_serial(),
    })
}

fn validate_frame_binding(root: &FinishedRoot) -> Result<(), Box<dyn Error>> {
    let record = root.closed.record();
    if record.identity() != root.receipt.root_identity()
        || record.state_revision() != root.receipt.state_revision()
        || record.record_hash() != root.receipt.record_hash()
    {
        return Err("KUC closed frame and forwarding receipt are not bound".into());
    }
    Ok(())
}

fn write_media(
    root: &FinishedRoot,
    output: &Path,
    root_digest: &str,
) -> Result<MediaEvidence, Box<dyn Error>> {
    let record = root.closed.record();
    let artifact = FullRootArtifactWriter::new().write(&root.closed, output, STAGE_ID)?;
    if artifact.root_record_hash() != root_digest || artifact.pixel_hash() != record.rgba_hash() {
        return Err("KUC artifact receipt is not bound to the observed root".into());
    }

    Ok(MediaEvidence {
        image_path: artifact
            .png_path()
            .strip_prefix(output)?
            .display()
            .to_string(),
        manifest_path: artifact
            .manifest_path()
            .strip_prefix(output)?
            .display()
            .to_string(),
        image_sha256: artifact.png_sha256().to_owned(),
        pixel_sha256: artifact.pixel_hash().to_owned(),
    })
}
