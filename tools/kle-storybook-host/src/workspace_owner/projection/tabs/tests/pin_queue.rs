use super::fixture::record_identity;
use super::*;

fn queue_pin(case: &mut Case, slot: usize) -> TestResult {
    case.accepted(
        1,
        TabStripProposalOperation::SetPinned {
            tab: case.tabs[slot].clone(),
            pinned: true,
        },
    )
}

#[test]
fn pin_defers_membership_and_save_until_one_update() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let mut before = case.snapshot()?;
    let files = before.files.clone();
    before.pending_tab_pin = Some(0);
    before.pending_tab_pin_identity = Some(record_identity(&case, 0)?);
    queue_pin(&mut case, 0)?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_member_unlinked(&case)?;
    assert_eq!(
        &case.snapshot()?.files[..case.files.len()],
        &files[..case.files.len()]
    );
    assert_pin_receipts(&case, 0, Some(true))?;
    let after = case.snapshot()?;
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

fn assert_member_unlinked(case: &Case) -> TestResult {
    assert!(case.owner.borrow().view().documents[0].pinned);
    assert!(
        case.owner.borrow().view().groups.groups()[0]
            .members
            .is_empty()
    );
    assert_eq!(
        group_operations::persisted_session(case)?["groups"][0]["members"],
        serde_json::json!([])
    );
    Ok(())
}

fn assert_pin_receipts(case: &Case, slot: usize, expected: Option<bool>) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::PinQueued(index),
        WorkspaceTabOutcome::Pin(operation),
    ] = records.as_slice()
    else {
        return Err("pin receipt pair missing".into());
    };
    assert_eq!(*index, slot);
    operation.binding_epoch?;
    assert_eq!(operation.outcome.pinned, expected);
    let save = operation
        .outcome
        .persistence
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!save.has_failed());
    assert!(!save.attempts.is_empty());
    Ok(())
}

#[test]
fn vanished_pin_target_is_rejected_without_save_and_not_retried() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    queue_pin(&mut case, 2)?;
    case.owner
        .borrow_mut()
        .force_close_document(2)?
        .binding_epoch?;
    assert_eq!(case.owner.borrow().pending_tab_pin(), Some(2));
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
    assertions::assert_unchanged(&case, &before)?;
    let after = case.snapshot()?;
    assert!(after.pending_tab_pin.is_none());
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

#[test]
fn rejected_popup_and_group_only_consumer_do_not_erase_pin_request() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    queue_pin(&mut case, 0)?;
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
    assert_pin_receipts(&case, 0, Some(true))
}

#[test]
fn pin_and_selection_compete_for_one_slot_without_applying_both() -> TestResult {
    for pin_last in [false, true] {
        let mut case = Case::new(Some(0), false)?;
        let mut before = case.snapshot()?;
        let files = before.files.clone();
        queue_competing_pair(&mut case, pin_last)?;
        if pin_last {
            before.pending_tab_pin = Some(0);
            before.pending_tab_pin_identity = Some(record_identity(&case, 0)?);
        } else {
            before.pending_tab_selection = Some(case.files[2].clone());
        }
        assertions::assert_unchanged(&case, &before)?;
        case.advance_workspace_update()?;
        assert_competing_result(&case, pin_last)?;
        assert_eq!(
            &case.snapshot()?.files[..case.files.len()],
            &files[..case.files.len()]
        );
    }
    Ok(())
}

fn queue_competing_pair(case: &mut Case, pin_last: bool) -> TestResult {
    let pin = TabStripProposalOperation::SetPinned {
        tab: case.tabs[0].clone(),
        pinned: true,
    };
    let select = TabStripProposalOperation::SelectTab(case.tabs[2].clone());
    let pair = if pin_last {
        [select, pin]
    } else {
        [pin, select]
    };
    for (nonce, operation) in [1, 2].into_iter().zip(pair) {
        case.accepted(nonce, operation)?;
    }
    Ok(())
}

fn assert_competing_result(case: &Case, pin_last: bool) -> TestResult {
    let owner = case.owner.borrow();
    assert_eq!(
        owner.view().raw_active_index,
        Some(if pin_last { 0 } else { 2 })
    );
    assert_eq!(owner.view().documents[0].pinned, pin_last);
    assert!(owner.pending_tab_pin().is_none());
    assert!(owner.pending_tab_selection().is_none());
    let valid = match case.log.drain().as_slice() {
        [
            WorkspaceTabOutcome::SelectionQueued(path),
            WorkspaceTabOutcome::PinQueued(0),
            WorkspaceTabOutcome::Pin(_),
        ] => pin_last && path == &case.files[2],
        [
            WorkspaceTabOutcome::PinQueued(0),
            WorkspaceTabOutcome::SelectionQueued(path),
            WorkspaceTabOutcome::Selection(_),
        ] => !pin_last && path == &case.files[2],
        _ => false,
    };
    assert!(valid);
    Ok(())
}
