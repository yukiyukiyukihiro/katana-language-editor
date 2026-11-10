use super::*;

#[test]
fn restore_and_pin_compete_for_the_same_slot_without_applying_both() -> TestResult {
    for restore_last in [false, true] {
        let mut case = closed_case()?;
        let mut before = case.snapshot()?;
        queue_pair(&mut case, restore_last)?;
        if restore_last {
            before.pending_tab_restore = true;
        } else {
            before.pending_tab_pin = Some(0);
            before.pending_tab_pin_identity = Some(fixture::record_identity(&case, 0)?);
        }
        assertions::assert_unchanged(&case, &before)?;
        case.advance_workspace_update()?;
        assert_result(&case, restore_last)?;
        assert_eq!(
            &case.snapshot()?.files[..case.files.len()],
            &before.files[..case.files.len()]
        );
    }
    Ok(())
}

fn queue_pair(case: &mut Case, restore_last: bool) -> TestResult {
    let pin = TabStripProposalOperation::SetPinned {
        tab: case.tabs[0].clone(),
        pinned: true,
    };
    let restore = TabStripProposalOperation::RestoreClosed;
    let pair = if restore_last {
        [pin, restore]
    } else {
        [restore, pin]
    };
    for (nonce, operation) in [1, 2].into_iter().zip(pair) {
        case.accepted(nonce, operation)?;
    }
    Ok(())
}

fn assert_result(case: &Case, restore_last: bool) -> TestResult {
    let after = case.snapshot()?;
    assert_eq!(after.raw_active, Some(if restore_last { 2 } else { 0 }));
    assert_eq!(after.documents[0].pinned, !restore_last);
    assert_eq!(
        after.recently_closed,
        if restore_last {
            vec![]
        } else {
            vec![(case.files[2].clone(), false)]
        }
    );
    assert!(!after.pending_tab_restore);
    assert!(after.pending_tab_pin.is_none());
    assert_receipts(case, restore_last)
}

fn assert_receipts(case: &Case, restore_last: bool) -> TestResult {
    let valid = match case.log.drain().as_slice() {
        [
            WorkspaceTabOutcome::PinQueued(0),
            WorkspaceTabOutcome::RestoreQueued,
            WorkspaceTabOutcome::Restore(operation),
        ] => {
            restore_last
                && operation
                    .outcome
                    .as_ref()
                    .is_some_and(|report| report.path == case.files[2])
        }
        [
            WorkspaceTabOutcome::RestoreQueued,
            WorkspaceTabOutcome::PinQueued(0),
            WorkspaceTabOutcome::Pin(operation),
        ] => !restore_last && operation.outcome.pinned == Some(true),
        _ => false,
    };
    assert!(valid);
    Ok(())
}
