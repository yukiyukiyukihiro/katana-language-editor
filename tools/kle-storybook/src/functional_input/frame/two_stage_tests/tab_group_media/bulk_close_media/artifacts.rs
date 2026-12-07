use super::{Case, TestResult, effect};
use serde::Serialize;
use std::{fs::OpenOptions, path::Path};

type Frames = (effect::FrameStamp, effect::FrameStamp, effect::FrameStamp);

pub(super) fn write(
    output: &Path,
    case: &Case,
    facts: effect::BulkCloseFacts,
    (queued, applied, settled): Frames,
) -> TestResult {
    write_json(
        output,
        "workspace-effect.json",
        &serde_json::json!({
            "schema": "kle.bulk-close-effect-diagnostic.v1",
            "queued_scope": case.id,
            "queued": queued, "applied": applied, "settled": settled,
            "queued_report_frame": facts.queued_frame, "applied_report_frame": facts.applied_frame,
            "binding_epoch": facts.epoch, "report_count": 2, "successful_session_writes": 1,
            "workspace_before_sha256": effect::workspace_snapshot_sha256(output, "workspace-before.json")?,
            "workspace_after_sha256": effect::workspace_snapshot_sha256(output, "workspace-after.json")?,
        }),
    )?;
    write_diagnostic(output, case)
}

fn write_diagnostic(output: &Path, case: &Case) -> TestResult {
    write_json(
        output,
        "bulk-close-diagnostic.json",
        &serde_json::json!({
            "schema": "kle.functional-bulk-close-media.v1",
            "case_id": case.id, "queued_scope": case.id,
            "input_origin": "storybook_kuc_pointer_diagnostic",
            "active_before": case.before_active, "active": case.active, "remaining_order": case.remaining,
            "source_files_unchanged": true, "applied_once": true,
        }),
    )
}

fn write_json(output: &Path, name: &str, data: &impl Serialize) -> TestResult {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join(name))?;
    serde_json::to_writer_pretty(file, data)?;
    Ok(())
}
