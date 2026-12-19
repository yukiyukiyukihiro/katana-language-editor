use super::*;

#[test]
fn queued_bulk_close_reselects_only_an_unloaded_retained_active_record() -> TestResult {
    for (action, active, pin, retained_slot) in [
        (Bulk::All, 0, true, 0),
        (Bulk::Others(1), 0, false, 0),
        (Bulk::Left(1), 0, false, 0),
        (Bulk::Right(1), 2, false, 1),
    ] {
        let mut case = fixture::case_with_setup(Some(active), false, |owner| {
            if pin {
                owner.toggle_pin(1)?.binding_epoch?;
            }
            Ok(())
        })?;
        let identity = record_identity(&case, usize::from(!pin))?;
        std::fs::write(&case.files[1], b"reloaded bytes\n")?;
        queue_and_apply(&mut case, action)?;
        assert_reselected(&case, retained_slot, identity)?;
    }
    Ok(())
}

fn assert_reselected(case: &Case, slot: usize, identity: uuid::Uuid) -> TestResult {
    let receipt = close_receipt(case)?;
    receipt.binding_epoch?;
    assert_eq!(
        receipt.outcome.outcome,
        crate::WorkspaceCloseOutcome::BulkProcessed
    );
    assert_eq!(
        receipt.outcome.unavailable,
        [crate::WorkspaceOwnerUnavailable::ClosedTabPreviews]
    );
    let report = receipt
        .outcome
        .reselected_active
        .ok_or("reselection missing")?;
    assert!(matches!(
        report.outcome,
        crate::DocumentSelectionOutcome::ReusedText
    ));
    assert!(report.append_save.is_none());
    assert_retained_document(case, slot, identity)
}

fn assert_retained_document(case: &Case, slot: usize, identity: uuid::Uuid) -> TestResult {
    assert_eq!(record_identity(case, slot)?, identity);
    let view = case.owner.borrow();
    let active = view.view();
    assert_eq!(active.raw_active_index, Some(slot));
    assert!(matches!(active.active,
        crate::ActiveDocumentView::Text { path, state }
        if path == case.files[1] && state.text == "reloaded bytes\n" && !state.dirty
    ));
    assert_eq!(std::fs::read(&case.files[1])?, b"reloaded bytes\n");
    Ok(())
}

fn close_receipt(
    case: &Case,
) -> TestResult<crate::WorkspaceOperation<crate::WorkspaceCloseReport>> {
    let mut records = case.log.drain().into_iter();
    let Some(WorkspaceTabOutcome::Close(operation)) = records.next() else {
        return Err("reselection close report missing".into());
    };
    if records.next().is_some() {
        return Err("close reported more than once".into());
    }
    Ok(operation)
}

#[test]
fn missing_unloaded_active_is_reported_without_reopen_or_history_corruption() -> TestResult {
    let mut case = Case::new(Some(1), false)?;
    let identity = record_identity(&case, 1)?;
    queue_and_apply(&mut case, Bulk::Others(1))?;
    let operation = close_receipt(&case)?;
    operation.binding_epoch?;
    let report = operation
        .outcome
        .reselected_active
        .as_ref()
        .ok_or("missing-file reselection missing")?;
    assert!(operation.outcome.persistence.is_some());
    assert!(matches!(
        report.outcome,
        crate::DocumentSelectionOutcome::RetainedUnloaded(_)
    ));
    assert_eq!(record_identity(&case, 0)?, identity);
    let after = case.snapshot()?;
    assert_eq!(
        after.recently_closed,
        vec![
            (case.files[0].clone(), false),
            (case.files[2].clone(), false)
        ]
    );
    assert_eq!(after.documents[0].path, case.files[1]);
    assert!(!case.files[1].exists());
    assert_no_second_apply(&case, &after)
}
