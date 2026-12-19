use super::*;
use crate::{WorkspaceCloseOutcome, WorkspaceOperation};

#[path = "proposals/pin_binding.rs"]
mod pin_binding;
use pin_binding::advance_pin_preserving_binding;

#[test]
fn pinned_menu_close_preserves_owner_pinned_outcome_without_changes() -> TestResult {
    let mut case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.toggle_pin(2)?;
        Ok(())
    })?;
    let before = case.snapshot()?;
    close_queue::queue_and_apply(&mut case, 0)?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Close(WorkspaceOperation { outcome, .. })]
            if outcome.outcome == WorkspaceCloseOutcome::Pinned
                && outcome.persistence.is_none() && outcome.reselected_active.is_none()
    ));
    assertions::assert_unchanged(&case, &before)
}

#[test]
fn mounted_tab_selection_updates_owner_and_keeps_typed_report() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let selected_path = case.files[2].clone();
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[2].clone()),
    )?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(0));
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::SelectionQueued(path)] if path == &selected_path
    ));
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(2));
    let records = case.log.drain();
    let [WorkspaceTabOutcome::Selection(operation)] = records.as_slice() else {
        return Err("selection report missing".into());
    };
    assert!(matches!(
        operation.outcome.outcome,
        crate::DocumentSelectionOutcome::ReusedText
    ));
    assert_eq!(operation.binding_epoch, Ok(1));
    Ok(())
}

#[test]
fn no_active_document_still_accepts_mounted_tab_proposal() -> TestResult {
    let mut case = Case::new(None, false)?;
    assert_eq!(case.owner.borrow().view().raw_active_index, None);
    let selected_path = case.files[0].clone();
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[0].clone()),
    )?;
    assert_eq!(case.owner.borrow().view().raw_active_index, None);
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::SelectionQueued(path)] if path == &selected_path
    ));
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(0));
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Selection(_)]
    ));
    Ok(())
}

#[test]
fn mounted_dirty_close_preserves_pending_confirmation_report() -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    close_queue::queue_and_apply(&mut case, 0)?;
    let mut records = case.log.drain();
    match records.pop() {
        Some(WorkspaceTabOutcome::Close(WorkspaceOperation {
            outcome,
            binding_epoch,
        })) => {
            assert_eq!(binding_epoch, Ok(0));
            assert_eq!(
                outcome.outcome,
                WorkspaceCloseOutcome::PendingConfirmation { index: 0 }
            );
            assert_eq!(
                outcome.unavailable,
                [crate::WorkspaceOwnerUnavailable::DirtyConfirmationUi]
            );
            assert!(outcome.persistence.is_none());
            assert!(outcome.reselected_active.is_none());
        }
        _ => return Err("close report missing".into()),
    }
    assert!(records.is_empty());
    Ok(())
}

#[path = "proposals/mounted_pin_reports_desired_state_and_group_collapse_is_reported.rs"]
mod mounted_effects;

#[test]
fn successful_pin_report_retains_failed_persistence_attempt() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let failed_settings = root.join("failed-settings");
    std::fs::create_dir(&failed_settings)?;
    case.owner.borrow_mut().context.store =
        crate::AppGroupStore::new(failed_settings, root.join("global.json"));
    case.accepted(
        1,
        TabStripProposalOperation::SetPinned {
            tab: case.tabs[2].clone(),
            pinned: true,
        },
    )?;
    assert!(!case.owner.borrow().view().documents[2].pinned);
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::PinQueued(2)]
    ));
    advance_pin_preserving_binding(&mut case)?;
    assert_failed_pin_save(&case)
}

fn assert_failed_pin_save(case: &Case) -> TestResult {
    let records = case.log.drain();
    let [WorkspaceTabOutcome::Pin(operation)] = records.as_slice() else {
        return Err("pin report missing".into());
    };
    assert_eq!(operation.binding_epoch, Ok(0));
    assert_eq!(operation.outcome.pinned, Some(true));
    let report = operation
        .outcome
        .persistence
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!report.attempts.is_empty());
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == crate::SaveStage::SettingsWrite
            && matches!(&attempt.outcome, crate::SaveOutcome::Failed(_))
    }));
    Ok(())
}

#[test]
fn offered_pin_already_at_requested_state_is_a_noop_without_another_save() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.owner.borrow_mut().toggle_pin(2)?;
    let _ = case.log.drain();
    let before = case.snapshot()?.files;
    case.accepted(
        1,
        TabStripProposalOperation::SetPinned {
            tab: case.tabs[2].clone(),
            pinned: true,
        },
    )?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Unchanged]
    ));
    assert_eq!(case.snapshot()?.files, before);
    Ok(())
}

#[test]
fn mounted_bulk_close_reports_operation_and_filesystem_effect() -> TestResult {
    let mut case = Case::new(Some(1), false)?;
    let before_files = case.snapshot()?.files;
    bulk_close_queue::queue_and_apply(&mut case, crate::WorkspaceBulkClose::All)?;
    let mut records = case.log.drain();
    match records.pop() {
        Some(WorkspaceTabOutcome::Close(WorkspaceOperation { outcome, .. })) => {
            assert_eq!(outcome.outcome, WorkspaceCloseOutcome::BulkProcessed);
            let report = outcome
                .persistence
                .ok_or("bulk persistence report missing")??;
            assert!(!report.attempts.is_empty());
        }
        _ => return Err("bulk close report missing".into()),
    }
    assert!(records.is_empty());
    assert!(case.owner.borrow().view().documents.is_empty());
    assert_ne!(case.snapshot()?.files, before_files);
    Ok(())
}
