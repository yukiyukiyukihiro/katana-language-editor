use super::*;

#[test]
fn relative_bulk_uses_the_same_anchor_after_a_prefix_record_closes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let identity = record_identity(&case, 2)?;
    case.accepted(1, operation(&case, Bulk::Others(2)))?;
    case.owner
        .borrow_mut()
        .force_close_document(0)?
        .binding_epoch?;
    assert_eq!(record_identity(&case, 1)?, identity);
    case.advance_workspace_update()?;
    assert_eq!(case.owner.borrow().view().documents.len(), 1);
    assert_eq!(case.owner.borrow().view().documents[0].path, case.files[2]);
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::BulkCloseQueued(Bulk::Others(2)), WorkspaceTabOutcome::Close(op)]
        if op.outcome.outcome == crate::WorkspaceCloseOutcome::BulkProcessed));
    Ok(())
}

#[test]
fn recreated_anchor_is_rejected_without_closing_or_saving_any_record() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let identity = record_identity(&case, 2)?;
    case.accepted(1, operation(&case, Bulk::Others(2)))?;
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
    before.pending_tab_bulk_close = None;
    case.advance_workspace_update()?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::BulkCloseQueued(Bulk::Others(2)),
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::UnknownTarget)
        ]
    ));
    assertions::assert_unchanged(&case, &before)?;
    assert_no_second_apply(&case, &before)
}

#[test]
fn all_uses_the_document_list_at_application_not_a_captured_uuid_set() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(1, operation(&case, Bulk::All))?;
    case.owner
        .borrow_mut()
        .select_document(&case.files[3], crate::SelectionIntent::Background)?
        .binding_epoch?;
    case.advance_workspace_update()?;
    assert!(case.owner.borrow().view().documents.is_empty());
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::BulkCloseQueued(Bulk::All), WorkspaceTabOutcome::Close(op)]
        if op.outcome.outcome == crate::WorkspaceCloseOutcome::BulkProcessed));
    Ok(())
}

#[test]
fn invalid_relative_index_does_not_erase_a_pending_selection() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[2].clone()),
    )?;
    let before = case.snapshot()?;
    for action in [
        Bulk::Others(usize::MAX),
        Bulk::Left(usize::MAX),
        Bulk::Right(usize::MAX),
    ] {
        assert!(!case.owner.borrow_mut().queue_tab_bulk_close(action));
        assertions::assert_unchanged(&case, &before)?;
    }
    Ok(())
}
