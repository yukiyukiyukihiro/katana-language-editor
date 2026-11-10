use super::*;

#[path = "restore_queue/competition.rs"]
mod competition;

pub(super) fn closed_case() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        owner.force_close_document(2)?.binding_epoch?;
        Ok(())
    })
}

#[test]
fn restore_keeps_history_and_all_state_until_one_update() -> TestResult {
    let mut case = closed_case()?;
    let mut before = case.snapshot()?;
    let files = before.files.clone();
    assert_eq!(before.recently_closed, vec![(case.files[2].clone(), false)]);
    before.pending_tab_restore = true;
    case.accepted(1, TabStripProposalOperation::RestoreClosed)?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_restored_path(&case, 2)?;
    assert_eq!(
        &case.snapshot()?.files[..case.files.len()],
        &files[..case.files.len()]
    );
    let after = case.snapshot()?;
    assert!(after.recently_closed.is_empty());
    assert!(!after.pending_tab_restore);
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

fn assert_restored_path(case: &Case, file: usize) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::RestoreQueued,
        WorkspaceTabOutcome::Restore(operation),
    ] = records.as_slice()
    else {
        return Err("restore receipt pair missing".into());
    };
    operation.binding_epoch?;
    let report = operation.outcome.as_ref().ok_or("restore omitted report")?;
    assert_eq!(report.path, case.files[file]);
    assert!(!report.saved_pin);
    let save = report
        .final_save
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!save.has_failed());
    Ok(())
}

#[test]
fn restore_uses_latest_history_at_apply_instead_of_freezing_accepted_path() -> TestResult {
    let mut case = closed_case()?;
    case.accepted(1, TabStripProposalOperation::RestoreClosed)?;
    case.owner
        .borrow_mut()
        .force_close_document(0)?
        .binding_epoch?;
    case.advance_workspace_update()?;
    assert_restored_path(&case, 0)?;
    assert_eq!(
        case.snapshot()?.recently_closed,
        vec![(case.files[2].clone(), false)]
    );
    Ok(())
}

#[test]
fn history_consumed_before_apply_reports_none_without_another_save() -> TestResult {
    let mut case = closed_case()?;
    case.accepted(1, TabStripProposalOperation::RestoreClosed)?;
    case.owner
        .borrow_mut()
        .restore_closed_document()?
        .binding_epoch?;
    let mut before = case.snapshot()?;
    assert!(before.recently_closed.is_empty());
    before.pending_tab_restore = false;
    case.advance_workspace_update()?;
    assert!(
        matches!(case.log.drain().as_slice(), [WorkspaceTabOutcome::RestoreQueued,
        WorkspaceTabOutcome::Restore(operation)] if operation.outcome.is_none())
    );
    assertions::assert_unchanged(&case, &before)
}

#[test]
fn rejected_popup_and_legacy_group_consumer_preserve_restore_request() -> TestResult {
    let mut case = closed_case()?;
    case.accepted(1, TabStripProposalOperation::RestoreClosed)?;
    let before = case.snapshot()?;
    let action = crate::GroupLifecycleAction::ToggleCollapse { id: "g".into() };
    assert_eq!(
        case.owner
            .borrow_mut()
            .queue_group_popup_action(action.clone()),
        Err(crate::GroupPopupActionSelectionError(action))
    );
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_group_popup_action()?
            .is_none()
    );
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_restored_path(&case, 2)
}
