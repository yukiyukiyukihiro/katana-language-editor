#![cfg(test)]

use super::{Fixture, TestResult, assert_media, effect, evidence, saved_session, tab_receipts};
use crate::functional_run::FunctionalRunState;
use kle_storybook_host::GroupLifecycleAction;
use serde_json::Value;

mod state;

use state::{
    assert_no_members, assert_persisted, assert_unchanged_except_collapse_and_active,
    assert_visible_members, setup,
};

const INPUT: &str = "input";
const APPLIED: &str = "applied";
const SETTLED: &str = "settled";
const SCHEMA: &str = "kle.functional-deferred-tab-index.v4";

#[test]
fn storybook_root_all_member_collapse_emits_clear_active_media() -> TestResult {
    let (mut fixture, group, before) = setup()?;
    let initial_bytes = super::checked_saved_session_bytes(&fixture)?;
    let initial: Value = serde_json::from_slice(&initial_bytes)?;
    let output = evidence::Output::new_with("KLE_TAB_GROUP_CLEAR_ACTIVE_EVIDENCE_DIR")?;
    let queued = record_input(&mut fixture, &group, before, &initial, output.path())?;
    let applied = record_idle(&mut fixture, &group, before, output.path(), APPLIED)?;
    let settled = record_idle(&mut fixture, &group, before, output.path(), SETTLED)?;
    assert_unchanged_except_collapse_and_active(&initial, &saved_session(&fixture)?, &group)?;
    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(
        &initial_bytes,
        &super::checked_saved_session_bytes(&fixture)?,
    )?;
    effect::write(
        &fixture.host,
        output.path(),
        before,
        &group,
        (queued, applied, settled),
    )?;
    output.write_deferred_index(&group, (INPUT, APPLIED, SETTLED), SCHEMA)?;
    state::assert_fresh_reopen(&fixture, &group)
}

fn record_input(
    fixture: &mut Fixture,
    group: &str,
    before: usize,
    initial: &Value,
    output: &std::path::Path,
) -> TestResult<effect::FrameStamp> {
    let position = super::header_position(fixture)?;
    fixture
        .host
        .input_frame(super::pointer_input(position, true), |_| Ok(()))?;
    let frame = fixture
        .host
        .input_observed_frame(super::pointer_input(position, false), |_| Ok(()))?;
    assert_eq!(tab_receipts(&fixture.host), before + 1);
    assert_eq!(saved_session(fixture)?, initial.clone());
    assert_eq!(
        fixture.owner.try_borrow()?.pending_group_popup_action(),
        Some(&GroupLifecycleAction::ToggleCollapse { id: group.into() })
    );
    assert_visible_members(&frame)?;
    write_stage(fixture, output, frame, INPUT)
}

fn record_idle(
    fixture: &mut Fixture,
    group: &str,
    before: usize,
    output: &std::path::Path,
    stage: &str,
) -> TestResult<effect::FrameStamp> {
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    assert_eq!(fixture.owner.try_borrow()?.view().raw_active_index, None);
    assert_no_members(&frame)?;
    state::assert_group_header(&frame)?;
    let stamp = write_stage(fixture, output, frame, stage)?;
    assert_eq!(tab_receipts(&fixture.host), before + 2);
    assert_persisted(fixture, group)?;
    Ok(stamp)
}

fn write_stage(
    fixture: &Fixture,
    output: &std::path::Path,
    frame: crate::functional_input::ObservedFrame<()>,
    stage: &str,
) -> TestResult<effect::FrameStamp> {
    let stamp = effect::FrameStamp::capture(&frame)?;
    let receipt = frame.write_artifact(&fixture.host, output, stage)?;
    assert_eq!(receipt.stage_id(), stage);
    assert_media(output, stage)?;
    Ok(stamp)
}
