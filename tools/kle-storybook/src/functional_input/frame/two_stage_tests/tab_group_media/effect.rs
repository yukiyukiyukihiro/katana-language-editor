#![cfg(test)]

use super::super::super::ObservedFrame;
use super::TestResult;
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use kle_storybook_host::{SaveOutcome, SaveStage, WorkspaceReportReceipt, WorkspaceSaveReport};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs::OpenOptions, path::Path};

mod bulk_close;
mod reorder;
pub(super) use bulk_close::BulkCloseFacts;

#[derive(Serialize)]
pub(super) struct FrameStamp {
    frame_number: u64,
    frame_serial: u64,
}

impl FrameStamp {
    pub(super) fn capture<T>(frame: &ObservedFrame<T>) -> TestResult<Self> {
        let receipt = frame.receipts.last().ok_or("missing frame receipt")?;
        Ok(Self {
            frame_number: frame.pass.0,
            frame_serial: receipt.forwarding_receipt().frame_serial(),
        })
    }

    pub(super) fn frame_number(&self) -> u64 {
        self.frame_number
    }
}

#[derive(Serialize)]
struct Effect<'a> {
    schema: &'static str,
    workspace_group_key: &'a str,
    queued: FrameStamp,
    applied: FrameStamp,
    settled: FrameStamp,
    binding_epoch: u64,
    successful_session_writes: usize,
    workspace_before_sha256: String,
    workspace_after_sha256: String,
}

pub(super) fn write(
    host: &StorybookHost,
    output: &Path,
    before: usize,
    key: &str,
    (queued, applied, settled): (FrameStamp, FrameStamp, FrameStamp),
) -> TestResult {
    let records = tab_reports(host, before);
    let (binding_epoch, successful_session_writes) =
        effect_facts(&records, key, (&queued, &applied, &settled))?;
    let workspace_before_sha256 = workspace_snapshot_sha256(output, "workspace-before.json")?;
    let workspace_after_sha256 = workspace_snapshot_sha256(output, "workspace-after.json")?;
    Effect {
        schema: "kle.deferred-tab-effect-diagnostic.v2",
        workspace_group_key: key,
        queued,
        applied,
        settled,
        binding_epoch,
        successful_session_writes,
        workspace_before_sha256,
        workspace_after_sha256,
    }
    .save(output)
}

pub(super) fn workspace_snapshot_sha256(output: &Path, name: &str) -> TestResult<String> {
    let bytes = std::fs::read(output.join(name))?;
    let digest = Sha256::digest(bytes);
    let hex = digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    Ok(format!("sha256:{hex}"))
}

fn effect_facts(
    records: &[(u64, &WorkspaceReportReceipt)],
    key: &str,
    (queued, applied, settled): (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<(u64, usize)> {
    let [
        (queued_frame, queued_receipt),
        (applied_frame, applied_receipt),
    ] = records
    else {
        return Err("expected exactly one queued report and one applied report".into());
    };
    assert_eq!(*queued_frame, queued.frame_number);
    assert_eq!(*applied_frame, applied.frame_number);
    assert!(applied.frame_number < settled.frame_number);
    assert_eq!(queued_receipt.queued_collapse_key(), Some(key));
    save_facts(applied_receipt)
}

impl Effect<'_> {
    fn save(&self, output: &Path) -> TestResult {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join("workspace-effect.json"))?;
        serde_json::to_writer_pretty(file, self)?;
        Ok(())
    }
}

pub(super) fn reorder_facts(
    host: &StorybookHost,
    before: usize,
    frames: (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<(u64, u64, usize)> {
    reorder::facts(&tab_reports(host, before), frames)
}

pub(super) fn bulk_close_facts(
    host: &StorybookHost,
    before: usize,
    scope: kle_storybook_host::WorkspaceBulkClose,
    frames: (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<BulkCloseFacts> {
    bulk_close::facts(&tab_reports(host, before), scope, frames)
}

pub(super) fn move_facts(
    host: &StorybookHost,
    before: usize,
    frames: (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<(u64, u64, usize)> {
    reorder::move_facts(&tab_reports(host, before), frames)
}

pub(super) fn tab_reports(
    host: &StorybookHost,
    before: usize,
) -> Vec<(u64, &WorkspaceReportReceipt)> {
    host.diagnostics
        .delivered()
        .into_iter()
        .filter_map(|sample| match &sample.record {
            DiagnosticRecord::TabEffect { frame, receipt } => Some((*frame, receipt)),
            _ => None,
        })
        .skip(before)
        .collect()
}

fn save_facts(receipt: &WorkspaceReportReceipt) -> TestResult<(u64, usize)> {
    let operation = receipt
        .group_save_outcome()
        .ok_or("missing applied group report")?;
    let epoch = *operation
        .binding_epoch
        .as_ref()
        .map_err(|error| error.to_string())?;
    let save = operation
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    Ok((epoch, successful_session_writes(save)?))
}

fn successful_session_writes(save: &WorkspaceSaveReport) -> TestResult<usize> {
    assert!(!save.has_failed());
    let writes = save
        .attempts
        .iter()
        .filter(|attempt| attempt.stage == SaveStage::V2Write)
        .collect::<Vec<_>>();
    assert!(
        matches!(writes.as_slice(), [attempt] if matches!(attempt.outcome, SaveOutcome::Succeeded))
    );
    Ok(writes.len())
}
