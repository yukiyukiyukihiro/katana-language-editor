#![cfg(test)]

use super::{
    APPLIED, INPUT, LABEL, SETTLED, TestResult, assert_media, effect, evidence, header_position,
    pointer_input, saved_session, tab_receipts, write_idle_frame,
};
use kle_storybook_host::{GroupLifecycleAction, SelectionIntent};
use serde_json::Value;

#[path = "outside_active_media/assertions.rs"]
mod assertions;

use assertions::{assert_collapsed, assert_outside_active};

const SCHEMA: &str = "kle.functional-deferred-tab-index.v5";

#[test]
fn storybook_root_collapse_preserves_outside_active_media() -> TestResult {
    let (mut fixture, group, before) = setup_outside_active()?;
    let initial_bytes = super::checked_saved_session_bytes(&fixture)?;
    let initial: Value = serde_json::from_slice(&initial_bytes)?;
    let active_path = fixture.root.join("second.md");
    let active_index = assert_outside_active(&fixture, &group, &active_path, None, &initial)?;

    let output = evidence::Output::new_with("KLE_TAB_GROUP_OUTSIDE_ACTIVE_EVIDENCE_DIR")?;
    let input_frame = capture_collapse_input(&mut fixture, &group, &initial, before)?;
    assert_outside_active(&fixture, &group, &active_path, Some(active_index), &initial)?;
    let input = write_stage(&fixture, output.path(), input_frame, INPUT)?;

    let (applied, settled) = capture_collapse_frames(
        &mut fixture,
        output.path(),
        &group,
        &active_path,
        active_index,
        &initial,
        before + 2,
    )?;
    write_collapse_evidence(
        &fixture,
        &output,
        &initial_bytes,
        before,
        &group,
        (input, applied, settled),
    )
}

fn write_collapse_evidence(
    fixture: &super::Fixture,
    output: &evidence::Output,
    initial_bytes: &[u8],
    before: usize,
    group: &str,
    frames: (effect::FrameStamp, effect::FrameStamp, effect::FrameStamp),
) -> TestResult {
    evidence::assert_sequence(output.path(), &[INPUT, APPLIED, SETTLED])?;
    output.write_snapshots(initial_bytes, &super::checked_saved_session_bytes(fixture)?)?;
    effect::write(&fixture.host, output.path(), before, group, frames)?;
    output.write_deferred_index(group, (INPUT, APPLIED, SETTLED), SCHEMA)
}

fn capture_collapse_input(
    fixture: &mut super::Fixture,
    group: &str,
    initial: &Value,
    before: usize,
) -> TestResult<crate::functional_input::ObservedFrame<()>> {
    let position = header_position(fixture)?;
    fixture
        .host
        .input_frame(pointer_input(position, true), |_| Ok(()))?;
    let input_frame = fixture
        .host
        .input_observed_frame(pointer_input(position, false), |_| Ok(()))?;
    assert_eq!(tab_receipts(&fixture.host), before + 1);
    assert_eq!(saved_session(fixture)?, *initial);
    assert_eq!(
        fixture.owner.try_borrow()?.pending_group_popup_action(),
        Some(&GroupLifecycleAction::ToggleCollapse {
            id: group.to_owned()
        })
    );
    Ok(input_frame)
}

fn setup_outside_active() -> TestResult<(super::Fixture, String, usize)> {
    let mut fixture = super::Fixture::new()?;
    let created = fixture.owner.try_borrow_mut()?.create_group_and_open(
        LABEL.into(),
        "#445566".into(),
        vec![fixture.root.join("document.md")],
    )?;
    created.binding_epoch?;
    created.outcome.dispatch.save_before_open?;
    let group = created.outcome.group_id;
    fixture.host.input_events(Vec::new())?;
    let path = fixture.root.join("second.md");
    let selected = fixture
        .owner
        .try_borrow_mut()?
        .select_document(&path, SelectionIntent::Foreground)?;
    selected.binding_epoch?;
    selected
        .outcome
        .append_save
        .ok_or("outside document append was not saved")??;
    fixture.host.input_events(Vec::new())?;
    assert!(matches!(
        fixture.owner.try_borrow()?.view().active,
        kle_storybook_host::ActiveDocumentView::Text { ref path, .. }
            if path == &fixture.root.join("second.md")
    ));
    let before = tab_receipts(&fixture.host);
    Ok((fixture, group, before))
}

fn capture_collapse_frames(
    fixture: &mut super::Fixture,
    out: &std::path::Path,
    group: &str,
    path: &std::path::Path,
    index: usize,
    initial: &Value,
    expected: usize,
) -> TestResult<(effect::FrameStamp, effect::FrameStamp)> {
    let applied = write_idle_frame(fixture, out, APPLIED)?;
    assert_applied_collapse(fixture, group, path, index, initial, expected)?;
    let settled = write_idle_frame(fixture, out, SETTLED)?;
    assert_applied_collapse(fixture, group, path, index, initial, expected)?;
    Ok((applied, settled))
}

fn assert_applied_collapse(
    fixture: &super::Fixture,
    group: &str,
    active_path: &std::path::Path,
    active_index: usize,
    initial: &Value,
    expected_receipts: usize,
) -> TestResult {
    assert_eq!(tab_receipts(&fixture.host), expected_receipts);
    assert_outside_active(fixture, group, active_path, Some(active_index), initial)?;
    assert_collapsed(fixture, group)
}

fn write_stage(
    fixture: &super::Fixture,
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
