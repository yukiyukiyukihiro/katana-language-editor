use super::super::super::consumer_artifact_intake::files::safe_file;
use super::super::super::fingerprint::sha256_hex;
use super::{Case, STAGES};
use serde::Deserialize;
use std::{fs, path::Path};
use workspace::{Workspace, check_workspace, expected};

mod workspace;

const DIAGNOSTIC_SCHEMA: &str = "kle.functional-bulk-close-media.v1";
const EFFECT_SCHEMA: &str = "kle.bulk-close-effect-diagnostic.v1";
const INPUT_ORIGIN: &str = "storybook_kuc_pointer_diagnostic";

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Checked {
    pub(super) frames: [FrameStamp; STAGES.len()],
    pub(super) before_active: String,
    pub(super) after_active: Option<String>,
    pub(super) before_index: usize,
    pub(super) after_index: Option<usize>,
    pub(super) binding_epoch: u64,
}
#[derive(Debug, PartialEq, Eq)]
pub(super) struct FrameStamp {
    frame_number: u64,
    pub(super) frame_serial: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Diagnostic {
    schema: String,
    active: Option<String>,
    active_before: String,
    applied_once: bool,
    case_id: String,
    input_origin: String,
    queued_scope: String,
    remaining_order: Vec<String>,
    source_files_unchanged: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
    frame_number: u64,
    frame_serial: u64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Effect {
    applied: Stamp,
    applied_report_frame: u64,
    binding_epoch: u64,
    queued: Stamp,
    queued_report_frame: u64,
    queued_scope: String,
    report_count: u64,
    schema: String,
    settled: Stamp,
    successful_session_writes: u64,
    workspace_after_sha256: String,
    workspace_before_sha256: String,
}

pub(super) fn validate(root: &Path, case: Case) -> Result<Checked, String> {
    let (diagnostic, _) = read_record::<Diagnostic>(root, "bulk-close-diagnostic.json")?;
    check_diagnostic(&diagnostic, case)?;
    let (before, before_bytes) = read_record::<Workspace>(root, "workspace-before.json")?;
    let (after, after_bytes) = read_record::<Workspace>(root, "workspace-after.json")?;
    check_workspace(&before, &after, case)?;
    let (effect, _) = read_record::<Effect>(root, "workspace-effect.json")?;
    check_effect(&effect, case, &before_bytes, &after_bytes)?;
    let before_active = before.path(&diagnostic.active_before)?;
    let after_active = diagnostic
        .active
        .as_deref()
        .map(|name| after.path(name))
        .transpose()?;
    Ok(Checked {
        frames: [effect.queued, effect.applied, effect.settled].map(|s| FrameStamp {
            frame_number: s.frame_number,
            frame_serial: s.frame_serial,
        }),
        before_index: before.index(&before_active)?,
        after_index: after_active
            .as_deref()
            .map(|path| after.index(path))
            .transpose()?,
        before_active,
        after_active,
        binding_epoch: effect.binding_epoch,
    })
}

fn check_diagnostic(v: &Diagnostic, case: Case) -> Result<(), String> {
    if v.schema != DIAGNOSTIC_SCHEMA
        || v.case_id != case.id()
        || v.queued_scope != case.id()
        || v.input_origin != INPUT_ORIGIN
        || !v.applied_once
        || !v.source_files_unchanged
    {
        return Err(
            "bulk-close diagnostic operation or schema differs from the KLE contract".into(),
        );
    }
    let (before, after, remaining) = expected(case);
    if v.active_before != before || v.active.as_deref() != after || v.remaining_order != remaining {
        return Err("bulk-close diagnostic result differs from the expected operation".into());
    }
    Ok(())
}
fn check_effect(effect: &Effect, case: Case, before: &[u8], after: &[u8]) -> Result<(), String> {
    let sequential = effect.queued.frame_number.checked_add(1) == Some(effect.applied.frame_number)
        && effect.applied.frame_number.checked_add(1) == Some(effect.settled.frame_number)
        && effect.queued.frame_serial.checked_add(1) == Some(effect.applied.frame_serial)
        && effect.applied.frame_serial.checked_add(1) == Some(effect.settled.frame_serial);
    if effect.schema != EFFECT_SCHEMA
        || effect.queued_scope != case.id()
        || effect.report_count != 2
        || effect.successful_session_writes != 1
        || effect.applied_report_frame != effect.applied.frame_number
        || effect.queued_report_frame != effect.queued.frame_number
        || effect.workspace_before_sha256 != sha256_hex(before)
        || effect.workspace_after_sha256 != sha256_hex(after)
        || !sequential
    {
        return Err("bulk-close effect frame, report, or exact-byte hash differs".into());
    }
    Ok(())
}
fn read_record<T: for<'de> Deserialize<'de>>(
    root: &Path,
    name: &str,
) -> Result<(T, Vec<u8>), String> {
    let path = safe_file(root, name, "bulk-close diagnostic input")?;
    let bytes = fs::read(path)
        .map_err(|error| format!("bulk-close diagnostic input cannot be read: {error}"))?;
    let value = serde_json::from_slice(&bytes)
        .map_err(|error| format!("bulk-close diagnostic input is invalid: {error}"))?;
    Ok((value, bytes))
}

#[cfg(test)]
#[path = "records/tests.rs"]
mod tests;
