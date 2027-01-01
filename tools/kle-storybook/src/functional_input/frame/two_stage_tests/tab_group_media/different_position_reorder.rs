#![cfg(test)]

use super::effect::FrameStamp;
use super::{
    Fixture, TestResult, checked_saved_session_bytes, evidence, reorder_effect, tab_receipts,
};
use crate::functional_input::ObservedFrame;
use crate::functional_run::FunctionalRunState;
use std::path::Path;

mod input;
mod state;

const SOURCE: &str = "second.md";
const LEFT: &str = "third.md";
const RIGHT: &str = "fourth.md";
const DOCUMENT: &str = "document.md";
const INPUT: &str = "drag-input";
const APPLIED: &str = "reorder-applied";
const SETTLED: &str = "reorder-settled";

#[test]
fn storybook_actual_different_position_drag_out_of_group_moves_second_across_slots() -> TestResult {
    let mut fixture = state::setup()?;
    let initial_bytes = checked_saved_session_bytes(&fixture)?;
    let before = tab_receipts(&fixture.host);
    let output = evidence::Output::new_with("KLE_TAB_GROUP_POSITION_REORDER_EVIDENCE_DIR")?;

    let input = input::drag_to_ungrouped_slot(&mut fixture)?;
    input::assert_order(&input, [SOURCE, DOCUMENT, LEFT, RIGHT])?;
    state::assert_old_state(&fixture, &initial_bytes)?;
    let input_frame = write_stage(&fixture, output.path(), input, INPUT)?;

    let (applied_frame, settled_frame, settled_bytes) =
        capture_after_move(&mut fixture, output.path(), before, &initial_bytes)?;

    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(&initial_bytes, &settled_bytes)?;
    reorder_effect::write_position_move(
        &fixture.host,
        &output,
        before,
        (input_frame, applied_frame, settled_frame),
    )
}

fn capture_after_move(
    fixture: &mut Fixture,
    output: &Path,
    before: usize,
    initial_bytes: &[u8],
) -> TestResult<(FrameStamp, FrameStamp, Vec<u8>)> {
    let applied = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    assert_eq!(tab_receipts(&fixture.host), before + 3);
    input::assert_order(&applied, [DOCUMENT, LEFT, SOURCE, RIGHT])?;
    let applied_bytes = state::assert_new_state(fixture, initial_bytes)?;
    let applied_frame = write_stage(fixture, output, applied, APPLIED)?;

    let settled = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    assert_eq!(tab_receipts(&fixture.host), before + 3);
    input::assert_order(&settled, [DOCUMENT, LEFT, SOURCE, RIGHT])?;
    let settled_bytes = state::assert_new_state(fixture, initial_bytes)?;
    assert_eq!(settled_bytes, applied_bytes);
    let settled_frame = write_stage(fixture, output, settled, SETTLED)?;
    Ok((applied_frame, settled_frame, settled_bytes))
}

fn write_stage(
    fixture: &Fixture,
    output: &Path,
    frame: ObservedFrame<()>,
    stage: &str,
) -> TestResult<FrameStamp> {
    let stamp = FrameStamp::capture(&frame)?;
    let receipt = frame.write_artifact(&fixture.host, output, stage)?;
    assert_eq!(receipt.stage_id(), stage);
    super::assert_media(output, stage)?;
    Ok(stamp)
}
