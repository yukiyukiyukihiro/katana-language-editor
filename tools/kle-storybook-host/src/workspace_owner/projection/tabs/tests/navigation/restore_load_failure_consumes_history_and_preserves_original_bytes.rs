use super::*;
use assertions::assert_unchanged;

#[test]
fn restore_load_failure_consumes_history_and_preserves_original_bytes() -> TestResult {
    let mut case = case_with_closed_document()?;
    let original_bytes = fs::read(&case.files[2])?;
    let backup = case.files[2].with_extension("md.restore-backup");
    fs::rename(&case.files[2], &backup)?;
    let mut expected = case.snapshot()?;
    case.accepted(1, TabStripProposalOperation::RestoreClosed)?;
    expected.pending_tab_restore = true;
    assert_unchanged(&case, &expected)?;
    case.advance_workspace_update()?;
    assert_failed_restore_consumed_history(&mut case)?;
    assert_eq!(fs::read(&backup)?, original_bytes);
    assert!(!case.files[2].exists());
    Ok(())
}

fn case_with_closed_document() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        let closed = owner.force_close_document(2)?;
        assert!(matches!(
            closed.outcome.outcome,
            WorkspaceCloseOutcome::Closed { .. }
        ));
        Ok(())
    })
}

fn assert_failed_restore_consumed_history(case: &mut Case) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::RestoreQueued,
        WorkspaceTabOutcome::Restore(crate::WorkspaceOperation {
            outcome: Some(report),
            ..
        }),
    ] = records.as_slice()
    else {
        return Err("restore load failure outcome missing".into());
    };
    assert!(matches!(
        report.selection.outcome,
        crate::DocumentSelectionOutcome::ForegroundLoadFailed(_)
    ));
    assert!(report.final_save.is_ok());
    assert!(
        case.owner
            .borrow()
            .coordinator
            .registry_for_owner()
            .recently_closed()
            .next()
            .is_none()
    );
    Ok(())
}
