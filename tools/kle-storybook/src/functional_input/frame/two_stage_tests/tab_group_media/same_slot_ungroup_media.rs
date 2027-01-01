use super::{Fixture, TestResult, effect::FrameStamp, evidence, reorder_effect, tab_receipts};
use crate::functional_input::ObservedFrame;
use crate::functional_run::FunctionalRunState;
use std::path::Path;

mod input;
mod no_op;
mod state;

const GROUP: &str = "Leading boundary";
const INPUT: &str = "drag-input";
const APPLIED: &str = "ungroup-applied";
const SETTLED: &str = "ungroup-settled";

#[test]
fn storybook_actual_same_slot_tab_drag_ungroups_and_emits_three_stage_media() -> TestResult {
    let mut fixture = state::fixture(true)?;
    let initial = evidence::checked_saved_session_bytes(&fixture)?;
    state::assert_unchanged_documents(&fixture, &initial)?;
    let before = tab_receipts(&fixture.host);
    let output = evidence::Output::new_with("KLE_TAB_GROUP_UNGROUP_EVIDENCE_DIR")?;

    let release = input::drag_to_leading_boundary(&mut fixture)?;
    assert_eq!(tab_receipts(&fixture.host), before + 2);
    assert_eq!(evidence::checked_saved_session_bytes(&fixture)?, initial);
    let queued = write_stage(&fixture, output.path(), release, INPUT, true)?;

    let applied = observe_ungrouped(&mut fixture, output.path(), APPLIED, &initial, before)?;
    let settled = observe_ungrouped(&mut fixture, output.path(), SETTLED, &initial, before)?;
    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(&initial, &evidence::checked_saved_session_bytes(&fixture)?)?;
    reorder_effect::write(
        &fixture.host,
        &output,
        before,
        (queued, applied, settled),
        INPUT,
        "kle.functional-tab-ungroup-index.v1",
    )
}

fn observe_ungrouped(
    fixture: &mut Fixture,
    output: &Path,
    stage: &str,
    initial: &[u8],
    before: usize,
) -> TestResult<FrameStamp> {
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    assert_eq!(tab_receipts(&fixture.host), before + 3);
    assert!(
        fixture
            .owner
            .try_borrow()?
            .view()
            .groups
            .groups()
            .is_empty()
    );
    state::assert_unchanged_documents(fixture, initial)?;
    write_stage(fixture, output, frame, stage, false)
}

fn write_stage(
    fixture: &Fixture,
    output: &Path,
    frame: ObservedFrame<()>,
    stage: &str,
    grouped: bool,
) -> TestResult<FrameStamp> {
    input::assert_tabs(&frame, grouped)?;
    let stamp = FrameStamp::capture(&frame)?;
    let receipt = frame.write_artifact(&fixture.host, output, stage)?;
    assert_eq!(receipt.stage_id(), stage);
    super::assert_media(output, stage)?;
    Ok(stamp)
}
