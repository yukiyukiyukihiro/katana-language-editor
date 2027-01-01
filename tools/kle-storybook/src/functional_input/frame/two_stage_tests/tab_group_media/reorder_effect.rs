use super::TestResult;
use super::effect::{FrameStamp, move_facts, reorder_facts, workspace_snapshot_sha256};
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

type Facts = fn(
    &StorybookHost,
    usize,
    (&FrameStamp, &FrameStamp, &FrameStamp),
) -> TestResult<(u64, u64, usize)>;

struct ReorderContract<'a> {
    input_stage: &'a str,
    index_schema: &'static str,
    operation: &'static str,
    facts: Facts,
}

pub(super) fn write(
    host: &StorybookHost,
    output: &Output,
    before: usize,
    (queued, applied, settled): (FrameStamp, FrameStamp, FrameStamp),
    input_stage: &str,
    index_schema: &'static str,
) -> TestResult {
    write_with(
        host,
        output,
        before,
        (queued, applied, settled),
        ReorderContract {
            input_stage,
            index_schema,
            operation: "same_position_processed",
            facts: reorder_facts,
        },
    )
}

pub(super) fn write_position_move(
    host: &StorybookHost,
    output: &Output,
    before: usize,
    stages: (FrameStamp, FrameStamp, FrameStamp),
) -> TestResult {
    write_with(
        host,
        output,
        before,
        stages,
        ReorderContract {
            input_stage: "drag-input",
            index_schema: "kle.functional-tab-position-reorder-index.v1",
            operation: "move_processed",
            facts: move_facts,
        },
    )
}

fn write_with(
    host: &StorybookHost,
    output: &Output,
    before: usize,
    (queued, applied, settled): (FrameStamp, FrameStamp, FrameStamp),
    contract: ReorderContract<'_>,
) -> TestResult {
    let facts = (contract.facts)(host, before, (&queued, &applied, &settled))?;
    let effect = make_effect(
        output,
        contract.operation,
        (queued, applied, settled),
        facts,
    )?;
    effect.save(output.path())?;
    output.write_index(&ReorderIndex {
        schema: contract.index_schema,
        input_origin: "synthetic_raw_input",
        dimensions: output.frame_dimensions(contract.input_stage)?,
    })
}

fn make_effect(
    output: &Output,
    operation: &'static str,
    (queued, applied, settled): (FrameStamp, FrameStamp, FrameStamp),
    (started_frame, binding_epoch, successful_session_writes): (u64, u64, usize),
) -> TestResult<ReorderEffect> {
    Ok(ReorderEffect {
        schema: "kle.tab-reorder-effect-diagnostic.v1",
        operation,
        started_frame,
        queued,
        applied,
        settled,
        binding_epoch,
        successful_session_writes,
        workspace_before_sha256: workspace_snapshot_sha256(output.path(), "workspace-before.json")?,
        workspace_after_sha256: workspace_snapshot_sha256(output.path(), "workspace-after.json")?,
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
