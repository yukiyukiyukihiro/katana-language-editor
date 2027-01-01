use super::host_state::HostStatePair;
use crate::functional_input::InputFailure;
use katana_language_editor_egui::KucRootBindingReceipt;
use katana_ui_core::egui::{
    OpaqueRootArtifactReceipt, text_command_surface::EguiTextCommandSurfaceHostRootFrame,
};
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    io,
    path::{Component, Path},
};
mod preflight;
#[cfg(test)]
mod tests;
mod writer;

const SCHEMA: &str = "kle.functional-frame-forwarding.v2";
const SHA256_HEX_LENGTH: usize = 64;

pub(super) use preflight::prepare;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WriterManifest {
    width: u32,
    height: u32,
    root_record_hash: String,
    pixel_hash: String,
    png_sha256: String,
    png_path: String,
}

#[derive(Serialize)]
struct ForwardingManifest<'a> {
    schema: &'static str,
    stage_id: &'a str,
    png_sha256: &'a str,
    pixel_hash: &'a str,
    root_record_hash: &'a str,
    accessibility_snapshot_hash: &'a str,
    pass_receipts: Vec<PassReceipt<'a>>,
    host: &'a HostStatePair,
}

#[derive(Serialize)]
struct PassReceipt<'a> {
    root_identity: &'a str,
    frame_serial: u64,
    presentation_revision: u64,
    state_revision: u64,
    record_hash: &'a str,
    paint_plan_hash: &'a str,
    accessibility_snapshot_hash: &'a str,
    correlation_fingerprint: &'a str,
    event_batch_fingerprint: &'a str,
    event_cardinality: usize,
    consumed_once: bool,
}

pub(super) fn validate(
    frame: &EguiTextCommandSurfaceHostRootFrame,
    receipts: &[KucRootBindingReceipt],
) -> Result<(), InputFailure> {
    validate_receipts(receipts).map_err(InputFailure::Observation)?;
    let Some(last) = receipts.last() else {
        return Err(InputFailure::Observation(
            "functional frame has no pass receipts",
        ));
    };
    let record = frame.record();
    if record.identity() != last.root_identity()
        || record.presentation_revision() != last.presentation_revision()
        || record.state_revision() != last.state_revision()
        || record.record_hash() != last.record_hash()
        || record.paint_plan_hash() != last.paint_plan_hash()
        || record.accessibility_snapshot_hash() != last.accessibility_snapshot_hash()
    {
        return Err(InputFailure::Observation(
            "final functional frame does not match its last pass receipt",
        ));
    }
    Ok(())
}

pub(super) fn write(
    output: &Path,
    stage: &str,
    artifact: &OpaqueRootArtifactReceipt,
    receipts: &[KucRootBindingReceipt],
    observations: &HostStatePair,
) -> Result<(), Box<dyn Error>> {
    let last = last_receipt(stage, artifact, receipts)?;
    let manifest = writer::read(output, stage, last)?;
    let pass_receipts = receipts.iter().map(snapshot).collect();
    let forwarding = ForwardingManifest {
        schema: SCHEMA,
        stage_id: stage,
        png_sha256: &manifest.png_sha256,
        pixel_hash: &manifest.pixel_hash,
        root_record_hash: &manifest.root_record_hash,
        accessibility_snapshot_hash: last.accessibility_snapshot_hash(),
        pass_receipts,
        host: observations,
    };
    writer::save(output, stage, &forwarding)
}

fn last_receipt<'a>(
    stage: &str,
    artifact: &OpaqueRootArtifactReceipt,
    receipts: &'a [KucRootBindingReceipt],
) -> Result<&'a KucRootBindingReceipt, Box<dyn Error>> {
    validate_stage(stage)?;
    validate_receipts(receipts).map_err(invalid_data)?;
    if artifact.stage_id() != stage {
        return Err(invalid_data("artifact stage does not match forwarding stage").into());
    }
    receipts
        .last()
        .ok_or_else(|| invalid_data("missing pass receipts").into())
}

fn validate_receipts(receipts: &[KucRootBindingReceipt]) -> Result<(), &'static str> {
    let Some(first) = receipts.first() else {
        return Err("functional frame has no pass receipts");
    };
    let identity = first.root_identity();
    let mut previous_revision = None;
    for receipt in receipts {
        if !receipt.consumed_once() {
            return Err("functional pass was not consumed once");
        }
        if receipt.root_identity() != identity {
            return Err("functional passes crossed root identity");
        }
        if previous_revision.is_some_and(|revision| receipt.presentation_revision() <= revision) {
            return Err("functional presentation revisions are not increasing");
        }
        previous_revision = Some(receipt.presentation_revision());
    }
    Ok(())
}

fn validate_stage(stage: &str) -> io::Result<()> {
    let mut components = Path::new(stage).components();
    if stage.is_empty()
        || stage.contains('/')
        || stage.contains('\\')
        || stage.contains('\0')
        || !matches!(components.next(), Some(Component::Normal(_)))
        || components.next().is_some()
    {
        return Err(invalid_data("stage must be one normal path component"));
    }
    Ok(())
}

fn is_sha256(value: &str) -> bool {
    value.len() == SHA256_HEX_LENGTH
        && value
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
}

fn snapshot(receipt: &KucRootBindingReceipt) -> PassReceipt<'_> {
    PassReceipt {
        root_identity: receipt.root_identity(),
        frame_serial: receipt.forwarding_receipt().frame_serial(),
        presentation_revision: receipt.presentation_revision(),
        state_revision: receipt.state_revision(),
        record_hash: receipt.record_hash(),
        paint_plan_hash: receipt.paint_plan_hash(),
        accessibility_snapshot_hash: receipt.accessibility_snapshot_hash(),
        correlation_fingerprint: receipt.correlation_fingerprint(),
        event_batch_fingerprint: receipt.event_batch_fingerprint(),
        event_cardinality: receipt.event_cardinality(),
        consumed_once: receipt.consumed_once(),
    }
}

fn invalid_data(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}
