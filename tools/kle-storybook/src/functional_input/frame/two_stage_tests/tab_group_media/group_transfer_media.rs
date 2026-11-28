#![cfg(test)]

use super::{
    Fixture, TestResult, assert_media, checked_saved_session_bytes, effect::FrameStamp, evidence,
    reorder_effect, tab_receipts,
};
use crate::functional_run::FunctionalRunState;
use serde_json::Value;
use std::path::Path;

mod input;
mod state;

const INPUT: &str = "drag-input";
const APPLIED: &str = "transfer-applied";
const SETTLED: &str = "transfer-settled";

#[test]
fn storybook_actual_cross_group_tab_drag_emits_three_stage_media() -> TestResult {
    let mut fixture = Fixture::new()?;
    let (source, target, before) = state::setup(&mut fixture)?;
    let initial_bytes = checked_saved_session_bytes(&fixture)?;
    let initial: Value = serde_json::from_slice(&initial_bytes)?;
    state::assert_membership(&fixture, &source, &target, false, &initial)?;

    let output = evidence::Output::new_with("KLE_TAB_GROUP_TRANSFER_EVIDENCE_DIR")?;
    let queued = input::capture(&mut fixture, output.path(), before)?;
    state::assert_membership(&fixture, &source, &target, false, &initial)?;
    let applied = write_idle(&mut fixture, output.path(), APPLIED)?;
    assert_eq!(tab_receipts(&fixture.host), before + 3);
    state::assert_membership(&fixture, &source, &target, true, &initial)?;
    let settled = write_idle(&mut fixture, output.path(), SETTLED)?;
    assert_eq!(tab_receipts(&fixture.host), before + 3);
    state::assert_membership(&fixture, &source, &target, true, &initial)?;
    state::assert_unchanged_documents(&fixture)?;

    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(&initial_bytes, &checked_saved_session_bytes(&fixture)?)?;
    state::assert_persisted_membership(&fixture, &initial, &source, &target)?;
    let after = serde_json::to_value(state::saved_groups(&fixture)?)?;
    write_diagnostic(output.path(), &source, &target, &initial["groups"], &after)?;
    write_transfer_effect(&fixture, &output, before, (queued, applied, settled))
}

fn write_transfer_effect(
    fixture: &Fixture,
    output: &evidence::Output,
    before: usize,
    stages: (FrameStamp, FrameStamp, FrameStamp),
) -> TestResult {
    reorder_effect::write(
        &fixture.host,
        output,
        before,
        stages,
        INPUT,
        "kle.functional-tab-reorder-index.v1",
    )
}

fn write_diagnostic(
    output: &Path,
    source: &str,
    target: &str,
    before: &Value,
    after: &Value,
) -> TestResult {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.join("cross-group-transfer-diagnostic.json"))?;
    serde_json::to_writer_pretty(
        file,
        &serde_json::json!({
            "classification": "diagnostic_only_not_intake_validation",
            "input_stage": INPUT,
            "applied_stage": APPLIED,
            "settled_stage": SETTLED,
            "source_group": source,
            "target_group": target,
            "groups_before": before,
            "groups_after": after,
        }),
    )?;
    Ok(())
}

fn write_idle(fixture: &mut Fixture, output: &Path, stage: &str) -> TestResult<FrameStamp> {
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    input::assert_transfer_applied(&frame)?;
    let stamp = FrameStamp::capture(&frame)?;
    let receipt = frame.write_artifact(&fixture.host, output, stage)?;
    assert_eq!(receipt.stage_id(), stage);
    assert_media(output, stage)?;
    Ok(stamp)
}
