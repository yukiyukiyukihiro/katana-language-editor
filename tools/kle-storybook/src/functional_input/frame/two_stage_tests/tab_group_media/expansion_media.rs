#![cfg(test)]

use super::expansion::{assert_member_role, assert_saved_expansion, click_header, toggle};
use super::{Fixture, TestResult, assert_media, effect, evidence, setup, tab_receipts};
use crate::functional_input::ObservedFrame;
use crate::functional_run::FunctionalRunState;
use egui::accesskit::Role;
use kle_storybook_host::GroupLifecycleAction;

const INPUT: &str = "input";
const APPLIED: &str = "applied";
const SETTLED: &str = "settled";

#[test]
fn storybook_root_expansion_emits_three_stage_media_and_snapshots() -> TestResult {
    let (mut fixture, group, before) = setup()?;
    toggle(&mut fixture, &group, before, Some(Role::Label))?;
    let collapsed_bytes = super::checked_saved_session_bytes(&fixture)?;
    let output = evidence::Output::new_with("KLE_TAB_GROUP_EXPANSION_EVIDENCE_DIR")?;
    let stamps = capture_expansion(&mut fixture, &group, before, output.path())?;
    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(
        &collapsed_bytes,
        &super::checked_saved_session_bytes(&fixture)?,
    )?;
    effect::write(&fixture.host, output.path(), before + 2, &group, stamps)?;
    output.write_deferred_index(
        &group,
        (INPUT, APPLIED, SETTLED),
        "kle.functional-deferred-tab-index.v3",
    )
}

fn capture_expansion(
    fixture: &mut Fixture,
    group: &str,
    before: usize,
    output: &std::path::Path,
) -> TestResult<(effect::FrameStamp, effect::FrameStamp, effect::FrameStamp)> {
    let input = click_header(fixture)?;
    assert_member_role(&input, None)?;
    assert_eq!(tab_receipts(&fixture.host), before + 3);
    assert_eq!(
        fixture.owner.try_borrow()?.pending_group_popup_action(),
        Some(&GroupLifecycleAction::ToggleCollapse { id: group.into() })
    );
    let input_stamp = write_stage(fixture, output, input, INPUT)?;
    let applied = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let applied_stamp = write_applied(fixture, group, before, output, applied)?;
    let settled = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let settled_stamp = write_stage(fixture, output, settled, SETTLED)?;
    assert_eq!(tab_receipts(&fixture.host), before + 4);
    assert_saved_expansion(fixture, group)?;
    Ok((input_stamp, applied_stamp, settled_stamp))
}

fn write_applied(
    fixture: &Fixture,
    group: &str,
    before: usize,
    output: &std::path::Path,
    frame: ObservedFrame<()>,
) -> TestResult<effect::FrameStamp> {
    assert_member_role(&frame, Some(Role::Button))?;
    let stamp = write_stage(fixture, output, frame, APPLIED)?;
    assert_eq!(tab_receipts(&fixture.host), before + 4);
    assert_saved_expansion(fixture, group)?;
    Ok(stamp)
}

fn write_stage(
    fixture: &Fixture,
    output: &std::path::Path,
    frame: ObservedFrame<()>,
    stage: &str,
) -> TestResult<effect::FrameStamp> {
    let stamp = effect::FrameStamp::capture(&frame)?;
    let receipt = frame.write_artifact(&fixture.host, output, stage)?;
    assert_eq!(receipt.stage_id(), stage);
    assert_media(output, stage)?;
    Ok(stamp)
}
