use super::*;

#[test]
fn selection_and_close_share_one_candidate_and_only_the_latest_is_applied() -> TestResult {
    for close_last in [false, true] {
        let mut case = Case::new(Some(0), false)?;
        let identity = record_identity(&case, 2)?;
        let mut before = case.snapshot()?;
        queue_pair(&mut case, close_last)?;
        if close_last {
            before.pending_tab_close_identity = Some(identity);
        } else {
            before.pending_tab_selection = Some(case.files[2].clone());
        }
        assertions::assert_unchanged(&case, &before)?;
        case.advance_workspace_update()?;
        assert_result(&case, identity, close_last)?;
    }
    Ok(())
}

fn queue_pair(case: &mut Case, close_last: bool) -> TestResult {
    let select = TabStripProposalOperation::SelectTab(case.tabs[2].clone());
    let close = TabStripProposalOperation::RequestClose(case.tabs[2].clone());
    let pair = if close_last {
        [select, close]
    } else {
        [close, select]
    };
    for (nonce, operation) in [1, 2].into_iter().zip(pair) {
        case.accepted(nonce, operation)?;
    }
    Ok(())
}

fn assert_result(case: &Case, identity: uuid::Uuid, close_last: bool) -> TestResult {
    let records = case.log.drain();
    let owner = case.owner.borrow();
    let view = owner.view();
    if close_last {
        assert!(matches!(records.as_slice(),
            [WorkspaceTabOutcome::SelectionQueued(path), WorkspaceTabOutcome::CloseQueued(record),
             WorkspaceTabOutcome::Close(operation)]
            if path == &case.files[2] && *record == identity && matches!(&operation.outcome.outcome,
                crate::WorkspaceCloseOutcome::Closed { path: Some(closed) } if closed == path)));
        assert_eq!(view.documents.len(), 2);
        assert_eq!(view.raw_active_index, Some(0));
    } else {
        assert!(matches!(records.as_slice(),
            [WorkspaceTabOutcome::CloseQueued(record), WorkspaceTabOutcome::SelectionQueued(path),
             WorkspaceTabOutcome::Selection(operation)]
            if *record == identity && path == &case.files[2] && operation.binding_epoch.is_ok()));
        assert_eq!(view.documents.len(), 3);
        assert_eq!(view.raw_active_index, Some(2));
    }
    Ok(())
}
