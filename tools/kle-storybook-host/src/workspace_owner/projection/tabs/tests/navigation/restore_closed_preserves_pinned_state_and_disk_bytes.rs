use super::*;
use assertions::assert_unchanged;

#[test]
fn restore_closed_preserves_pinned_state_and_disk_bytes() -> TestResult {
    let mut case = case_with_pinned_closed_document()?;
    let document_bytes = fs::read(&case.files[2])?;
    let before_restore = fs::read(&case.files[2])?;
    let mut expected = case.snapshot()?;
    case.accepted(1, TabStripProposalOperation::RestoreClosed)?;
    expected.pending_tab_restore = true;
    assert_unchanged(&case, &expected)?;
    case.advance_workspace_update()?;
    assert_restored_document_report(&mut case)?;
    assert_eq!(fs::read(&case.files[2])?, document_bytes);
    assert_eq!(fs::read(&case.files[2])?, before_restore);
    Ok(())
}

fn case_with_pinned_closed_document() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        owner.toggle_pin(2)?;
        let closed = owner.force_close_document(0)?;
        assert!(matches!(
            closed.outcome.outcome,
            WorkspaceCloseOutcome::Closed { .. }
        ));
        Ok(())
    })
}

fn assert_restored_document_report(case: &mut Case) -> TestResult {
    let records = case.log.drain();
    match records.as_slice() {
        [
            WorkspaceTabOutcome::RestoreQueued,
            WorkspaceTabOutcome::Restore(crate::WorkspaceOperation {
                outcome: Some(report),
                ..
            }),
        ] => {
            assert_eq!(report.path, case.files[2]);
            assert!(report.saved_pin);
            assert!(matches!(
                report.selection.outcome,
                crate::DocumentSelectionOutcome::OpenedText
            ));
            assert!(report.final_save.as_ref().is_ok_and(|save| {
                save.attempts
                    .iter()
                    .all(|attempt| !matches!(attempt.outcome, crate::SaveOutcome::Failed(_)))
            }));
            Ok(())
        }
        _ => Err("typed restore report missing".into()),
    }
}
