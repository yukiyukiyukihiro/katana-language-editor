use super::fixture::record_identity;
use super::*;

mod competition;

pub(super) fn queue_and_apply(case: &mut Case, slot: usize) -> TestResult {
    let identity = record_identity(case, slot)?;
    let mut before = case.snapshot()?;
    before.pending_tab_close_identity = Some(identity);
    case.accepted(
        1,
        TabStripProposalOperation::RequestClose(case.tabs[slot].clone()),
    )?;
    assertions::assert_unchanged(case, &before)?;
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::CloseQueued(record)] if *record == identity));
    case.advance_workspace_update()
}

#[test]
fn close_is_applied_once_after_acceptance_without_early_document_or_disk_changes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let path = case.files[2].clone();
    queue_and_apply(&mut case, 2)?;
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Close(operation)]
        if operation.binding_epoch.is_ok()
            && matches!(&operation.outcome.outcome,
                crate::WorkspaceCloseOutcome::Closed { path: Some(closed) } if closed == &path)));
    assert!(
        !case
            .owner
            .borrow()
            .view()
            .documents
            .iter()
            .any(|doc| doc.path == path)
    );
    let after = case.snapshot()?;
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

#[test]
fn queued_close_rejects_recreated_same_path_record_without_effect_or_save() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let identity = record_identity(&case, 2)?;
    case.accepted(
        1,
        TabStripProposalOperation::RequestClose(case.tabs[2].clone()),
    )?;
    case.owner
        .borrow_mut()
        .force_close_document(2)?
        .binding_epoch?;
    case.owner
        .borrow_mut()
        .select_document(&case.files[2], crate::SelectionIntent::Background)?
        .binding_epoch?;
    assert_ne!(record_identity(&case, 2)?, identity);
    let mut before = case.snapshot()?;
    before.pending_tab_close_identity = None;
    case.advance_workspace_update()?;
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::CloseQueued(record),
         WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::UnknownTarget)] if *record == identity));
    assertions::assert_unchanged(&case, &before)
}

#[test]
fn queued_close_follows_record_when_a_prefix_document_closes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let identity = record_identity(&case, 2)?;
    let path = case.files[2].clone();
    case.accepted(
        1,
        TabStripProposalOperation::RequestClose(case.tabs[2].clone()),
    )?;
    case.owner
        .borrow_mut()
        .force_close_document(0)?
        .binding_epoch?;
    assert_eq!(record_identity(&case, 1)?, identity);
    case.advance_workspace_update()?;
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::CloseQueued(record), WorkspaceTabOutcome::Close(operation)]
        if *record == identity && matches!(&operation.outcome.outcome,
            crate::WorkspaceCloseOutcome::Closed { path: Some(closed) } if closed == &path)));
    assert_eq!(case.owner.borrow().view().documents.len(), 1);
    assert_eq!(case.owner.borrow().view().documents[0].path, case.files[1]);
    Ok(())
}

#[test]
fn invalid_close_slot_preserves_existing_selection_candidate() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[2].clone()),
    )?;
    let before = case.snapshot()?;
    assert!(!case.owner.borrow_mut().queue_tab_close(usize::MAX));
    assertions::assert_unchanged(&case, &before)
}

#[test]
fn rejected_popup_and_group_only_consumer_preserve_the_close_candidate() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::RequestClose(case.tabs[2].clone()),
    )?;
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
    assert_eq!(case.owner.borrow().view().documents.len(), 2);
    Ok(())
}
