use super::fixture::record_identity;
use super::*;

fn queue_b(case: &mut Case) -> TestResult {
    case.accepted(
        1,
        TabStripProposalOperation::SetPinned {
            tab: case.tabs[2].clone(),
            pinned: true,
        },
    )
}

#[test]
fn shifted_pin_target_does_not_modify_the_record_that_reuses_its_old_slot() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.owner
        .borrow_mut()
        .select_document(&case.files[3], crate::SelectionIntent::Background)?
        .binding_epoch?;
    let identity = record_identity(&case, 2)?;
    queue_b(&mut case)?;
    case.owner
        .borrow_mut()
        .force_close_document(0)?
        .binding_epoch?;
    assert_eq!(record_identity(&case, 1)?, identity);
    assert_eq!(case.owner.borrow().view().documents[2].path, case.files[3]);
    case.advance_workspace_update()?;
    assert_shifted_result(&case)
}

fn assert_shifted_result(case: &Case) -> TestResult {
    let documents = case.owner.borrow().view().documents;
    assert_eq!(documents[0].path, case.files[2]);
    assert!(documents[0].pinned);
    assert!(
        documents
            .iter()
            .any(|record| record.path == case.files[3] && !record.pinned)
    );
    assert!(
        matches!(case.log.drain().as_slice(), [WorkspaceTabOutcome::PinQueued(2),
        WorkspaceTabOutcome::Pin(operation)] if operation.outcome.pinned == Some(true))
    );
    Ok(())
}

#[test]
fn recreated_record_at_the_same_path_does_not_inherit_the_pending_pin() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let identity = record_identity(&case, 2)?;
    queue_b(&mut case)?;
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
    before.pending_tab_pin = None;
    before.pending_tab_pin_identity = None;
    case.advance_workspace_update()?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [
            WorkspaceTabOutcome::PinQueued(2),
            WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::UnknownTarget)
        ]
    ));
    assertions::assert_unchanged(&case, &before)
}

#[test]
fn invalid_pin_slot_does_not_replace_an_existing_selection_request() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[2].clone()),
    )?;
    let before = case.snapshot()?;
    assert!(!case.owner.borrow_mut().queue_tab_pin(usize::MAX));
    assertions::assert_unchanged(&case, &before)?;
    assert!(
        matches!(case.log.drain().as_slice(), [WorkspaceTabOutcome::SelectionQueued(path)]
        if path == &case.files[2])
    );
    Ok(())
}
