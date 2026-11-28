use super::TestResult;
use super::effect::{FrameStamp, reorder_facts, workspace_snapshot_sha256};
use super::evidence::Output;
use crate::host_types::StorybookHost;
use serde::Serialize;
use std::{fs::OpenOptions, path::Path};

#[derive(Serialize)]
struct ReorderEffect {
    schema: &'static str,
    operation: &'static str,
    started_frame: u64,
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
    output: &Output,
    before: usize,
    (queued, applied, settled): (FrameStamp, FrameStamp, FrameStamp),
    input_stage: &str,
    index_schema: &'static str,
) -> TestResult {
    let (started_frame, binding_epoch, successful_session_writes) =
        reorder_facts(host, before, (&queued, &applied, &settled))?;
    let effect = ReorderEffect {
        schema: "kle.tab-reorder-effect-diagnostic.v1",
        operation: "same_position_processed",
        started_frame,
        queued,
        applied,
        settled,
        binding_epoch,
        successful_session_writes,
        workspace_before_sha256: workspace_snapshot_sha256(output.path(), "workspace-before.json")?,
        workspace_after_sha256: workspace_snapshot_sha256(output.path(), "workspace-after.json")?,
    };
    effect.save(output.path())?;
    output.write_index(&ReorderIndex {
        schema: index_schema,
        input_origin: "synthetic_raw_input",
        dimensions: output.frame_dimensions(input_stage)?,
    })
}

#[derive(Serialize)]
struct ReorderIndex {
    schema: &'static str,
    input_origin: &'static str,
    dimensions: (u32, u32),
}

impl ReorderEffect {
    fn save(&self, output: &Path) -> TestResult {
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join("workspace-reorder-effect.json"))?;
        serde_json::to_writer_pretty(file, self)?;
        Ok(())
    }
}
