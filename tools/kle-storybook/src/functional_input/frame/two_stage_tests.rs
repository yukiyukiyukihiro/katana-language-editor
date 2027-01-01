#![cfg(test)]

use super::host_state;
use crate::functional_cases::{ORIGINAL, SECONDARY};
use crate::functional_run::FunctionalRunState;
use crate::host_types::StorybookHost;
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use kle_storybook_host::{ActiveDocumentView, GroupLifecycleAction};
use std::rc::Rc;

mod diagnostic_delivery;
mod failure;
mod probe;
mod tab_group_media;
use failure::{assert_pass_failure, assert_sticky};
use probe::{Fixture, TestResult};

#[test]
fn queued_open_is_prepared_once_before_discarded_passes() -> TestResult {
    let mut fixture = Fixture::new()?;
    std::fs::write(fixture.root.join("third.md"), "third")?;
    let operation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        "queued".into(),
        "#445566".into(),
        vec![
            fixture.root.join("second.md"),
            fixture.root.join("third.md"),
        ],
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    let pending = fixture.owner.try_borrow()?.view().pending.len();
    assert!(pending > 0);
    let result = fixture.run(Vec::new(), true);
    let (result, snapshots) = fixture.collect(result)?;
    result?;
    assert_eq!(snapshots.len(), 4);
    assert!(
        snapshots.iter().all(|snapshot| snapshot == &snapshots[0]),
        "{snapshots:#?}"
    );
    assert_eq!(snapshots[0].pending.len(), pending - 1);
    assert_eq!(fixture.capture()?, snapshots[0]);
    Ok(())
}

#[test]
fn actual_context_keeps_source_and_owner_unchanged_until_forwarding() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.host.input_focus_text()?;
    fixture
        .host
        .input_events(FunctionalRunState::select_all())?;
    let result = fixture.run(vec![egui::Event::Text("replacement".into())], false);
    let (result, snapshots) = fixture.collect(result)?;
    result?;
    assert!(snapshots.len() >= 2);
    assert!(
        snapshots.iter().all(|snapshot| snapshot == &snapshots[0]),
        "{snapshots:#?}"
    );
    assert_ne!(host_state::capture(&fixture.owner)?, snapshots[0].active);
    match fixture.owner.try_borrow()?.view().active {
        ActiveDocumentView::Text { state, .. } => assert_eq!(state.text, "replacement"),
        _ => return Err("active text document missing".into()),
    }
    let after = fixture.capture()?;
    assert_eq!(after.files, snapshots[0].files);
    assert_eq!(after.pending, snapshots[0].pending);
    assert_eq!(after.workspace, snapshots[0].workspace);
    assert_eq!(
        std::fs::read(fixture.root.join("document.md"))?,
        ORIGINAL.as_bytes()
    );
    Ok(())
}

#[test]
fn pending_tab_action_is_applied_once_before_all_passes() -> TestResult {
    let (mut fixture, owner, group, before) = prepare_pending_tab_action()?;
    let result = fixture.run(Vec::new(), true);
    let (result, snapshots) = fixture.collect(result)?;
    result?;
    assert_eq!(snapshots.len(), 4);
    assert!(
        snapshots.iter().all(|snapshot| snapshot == &snapshots[0]),
        "{snapshots:#?}"
    );
    assert_eq!(fixture.capture()?, snapshots[0]);
    assert_eq!(tab_receipts(&fixture.host), before + 1);
    assert_pending_action_applied(&fixture, &owner, &group)
}

type PendingActionSetup = (
    Fixture,
    Rc<std::cell::RefCell<kle_storybook_host::WorkspaceAppOwner>>,
    String,
    usize,
);

fn prepare_pending_tab_action() -> TestResult<PendingActionSetup> {
    let mut fixture = Fixture::new()?;
    let owner = Rc::clone(&fixture.owner);
    let operation = owner.try_borrow_mut()?.create_group_and_open(
        "before".into(),
        "#445566".into(),
        vec![fixture.root.join("second.md")],
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    let group = operation.outcome.group_id;
    fixture.host.input_events(Vec::new())?;
    let before = tab_receipts(&fixture.host);
    owner
        .try_borrow_mut()?
        .queue_group_popup_action(GroupLifecycleAction::Rename {
            id: group.clone(),
            name: "after".into(),
        })?;
    assert!(owner.try_borrow()?.pending_group_popup_action().is_some());
    Ok((fixture, owner, group, before))
}

fn assert_pending_action_applied(
    fixture: &Fixture,
    owner: &Rc<std::cell::RefCell<kle_storybook_host::WorkspaceAppOwner>>,
    group: &str,
) -> TestResult {
    let owner = owner.try_borrow()?;
    assert!(owner.pending_group_popup_action().is_none());
    assert_eq!(
        owner
            .view()
            .groups
            .groups()
            .iter()
            .find(|item| item.id == group)
            .ok_or("group missing")?
            .name,
        "after"
    );
    assert_eq!(
        std::fs::read(fixture.root.join("second.md"))?,
        SECONDARY.as_bytes()
    );
    Ok(())
}

fn tab_receipts(host: &StorybookHost) -> usize {
    host.diagnostics
        .delivered()
        .into_iter()
        .filter(|sample| matches!(sample.record, DiagnosticRecord::TabEffect { .. }))
        .count()
}

#[test]
fn real_render_failure_retains_both_pass_errors_and_source() -> TestResult {
    let mut fixture = Fixture::new()?;
    let operation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        String::new(),
        "#445566".into(),
        vec![fixture.root.join("second.md")],
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    let result = fixture.run_input(empty_viewport_input(), true);
    let (result, snapshots) = fixture.collect(result)?;
    assert_eq!(snapshots.len(), 4);
    assert!(
        snapshots.iter().all(|snapshot| snapshot == &snapshots[0]),
        "{snapshots:#?}"
    );
    assert_eq!(fixture.capture()?, snapshots[0]);
    let terminal = match result {
        Err(crate::functional_input::InputFailure::Run(
            crate::functional_run::FunctionalRunError::Host(error),
        )) => error,
        other => return Err(format!("expected pass failures, got {other:?}").into()),
    };
    assert_pass_failure(&terminal)?;
    assert_sticky(&mut fixture, &terminal)
}

fn empty_viewport_input() -> egui::RawInput {
    egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::ZERO,
        )),
        ..crate::functional_run::FunctionalRunState::input()
    }
}
