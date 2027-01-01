#![cfg(test)]

use crate::workspace_owner::tests::fixture::Fixture;
use crate::{GroupLifecycleAction, TabDragAdmission, TabDragTerminal, WorkspaceLeaseProvider};
use katana_language_editor::HostProjectionProvider;
use std::{cell::RefCell, error::Error, rc::Rc};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn invalid_slot_and_supplied_root_and_occurrence_are_distinct() -> TestResult {
    let fixture = Fixture::new(Some(0), false)?;
    let root = Uuid::new_v4();
    assert!(
        fixture
            .owner
            .capture_tab_drag_checkpoint(root, 99, 0)?
            .is_none()
    );
    let checkpoint = capture(&fixture, root, 0)?;
    assert!(checkpoint.matches_owner(&fixture.owner, root)?);
    assert!(!checkpoint.matches_owner(&fixture.owner, Uuid::new_v4())?);
    let other = capture(&fixture, root, 1)?;
    assert!(checkpoint != other);
    Ok(())
}

#[test]
fn reissuing_same_inline_request_invalidates_checkpoint() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let root = Uuid::new_v4();
    fixture.owner.request_inline_rename_group("g".into());
    let checkpoint = capture(&fixture, root, 0)?;
    fixture.owner.request_inline_rename_group("g".into());
    assert!(!checkpoint.matches_owner(&fixture.owner, root)?);
    Ok(())
}

#[test]
fn recolor_aba_revokes_started_admission() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let root = Uuid::new_v4();
    let checkpoint = capture(&fixture, root, 0)?;
    let mut admission = TabDragAdmission::new(checkpoint.clone());
    let cut = admission.cut();
    admission.start(cut, &checkpoint)?;
    recolor(&mut fixture, "#445566")?;
    recolor(&mut fixture, "#112233")?;
    let current = capture(&fixture, root, 0)?;
    assert!(!checkpoint.matches_owner(&fixture.owner, root)?);
    assert!(matches!(
        admission.finish(cut, Some(&current))?,
        TabDragTerminal::Revoked
    ));
    Ok(())
}

#[test]
fn active_selection_aba_invalidates_checkpoint() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let root = Uuid::new_v4();
    let checkpoint = capture(&fixture, root, 0)?;
    fixture.foreground(2)?;
    fixture.foreground(0)?;
    assert!(!checkpoint.matches_owner(&fixture.owner, root)?);
    Ok(())
}

#[test]
fn reopening_same_path_does_not_restore_checkpoint() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let root = Uuid::new_v4();
    let checkpoint = capture(&fixture, root, 0)?;
    let report = fixture.owner.force_close_document(0)?;
    report.binding_epoch?;
    fixture.foreground(0)?;
    assert!(
        fixture
            .owner
            .capture_tab_drag_checkpoint(root, 2, 0)?
            .is_some()
    );
    assert_eq!(fixture.owner.view().documents[2].path, fixture.paths[0]);
    assert!(!checkpoint.matches_owner(&fixture.owner, root)?);
    Ok(())
}

#[test]
fn unchanged_operation_and_projection_preserve_checkpoint() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let root = Uuid::new_v4();
    let checkpoint = capture(&fixture, root, 0)?;
    recolor(&mut fixture, "#112233")?;
    let owner = Rc::new(RefCell::new(fixture.owner));
    let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
    provider
        .retain_lease()
        .map_err(|error| format!("{error:?}"))?;
    provider
        .synchronize_lease()
        .map_err(|error| format!("{error:?}"))?;
    assert!(checkpoint.matches_owner(&owner.borrow(), root)?);
    Ok(())
}

fn recolor(fixture: &mut Fixture, color: &str) -> TestResult {
    let report = fixture
        .owner
        .apply_group_lifecycle(GroupLifecycleAction::Recolor {
            id: "g".into(),
            color_hex: color.into(),
        })?;
    report.binding_epoch?;
    assert!(!report.outcome?.has_failed());
    Ok(())
}
fn capture(
    fixture: &Fixture,
    root: Uuid,
    occurrence: usize,
) -> Result<super::WorkspaceTabDragCheckpoint, Box<dyn Error>> {
    fixture
        .owner
        .capture_tab_drag_checkpoint(root, 0, occurrence)?
        .ok_or_else(|| "missing source checkpoint".into())
}
