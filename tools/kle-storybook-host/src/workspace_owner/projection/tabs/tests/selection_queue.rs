use super::*;

#[test]
fn selection_queue_leaves_everything_except_pending_unchanged_until_advance() -> TestResult {
    let mut case = fixture::case_with_setup(Some(0), false, |owner| {
        owner.set_search_modal_open(true)?.binding_epoch?;
        Ok(())
    })?;
    let mut before = case.snapshot()?;
    let files = before.files.clone();
    before.pending_tab_selection = Some(case.files[2].clone());
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[2].clone()),
    )?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_selected(&case)?;
    assert_eq!(
        &case.snapshot()?.files[..case.files.len()],
        &files[..case.files.len()]
    );
    let after = case.snapshot()?;
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

fn assert_selected(case: &Case) -> TestResult {
    let owner = case.owner.borrow();
    assert_eq!(owner.view().raw_active_index, Some(2));
    assert!(!owner.view().search_modal_open);
    assert!(owner.pending_tab_selection().is_none());
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::SelectionQueued(path), WorkspaceTabOutcome::Selection(operation)
    ] if path == &case.files[2] && matches!(operation.outcome.outcome, crate::DocumentSelectionOutcome::ReusedText)));
    Ok(())
}

#[test]
fn rejected_popup_and_legacy_group_consumer_preserve_queued_selection() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[2].clone()),
    )?;
    let before = case.snapshot()?;
    let unsupported = crate::GroupLifecycleAction::ToggleCollapse { id: "g".into() };
    let error = case
        .owner
        .borrow_mut()
        .queue_group_popup_action(unsupported.clone());
    assert_eq!(
        error,
        Err(crate::GroupPopupActionSelectionError(unsupported))
    );
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_group_popup_action()?
            .is_none()
    );
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_selected(&case)
}

#[test]
fn group_and_selection_compete_for_one_slot_in_received_order() -> TestResult {
    for selection_last in [false, true] {
        let mut case = Case::new(Some(0), false)?;
        let mut before = case.snapshot()?;
        queue_pair(&mut case, selection_last)?;
        if selection_last {
            before.pending_tab_selection = Some(case.files[2].clone());
        } else {
            before.pending_popup_action = Some(crate::GroupLifecycleAction::Recolor {
                id: "g".into(),
                color_hex: "#4A90D9".into(),
            });
        }
        assertions::assert_unchanged(&case, &before)?;
        case.advance_workspace_update()?;
        let owner = case.owner.borrow();
        assert_eq!(
            owner.view().raw_active_index,
            Some(if selection_last { 2 } else { 0 })
        );
        assert_eq!(
            owner.view().groups.groups()[0].color_hex,
            if selection_last { "#112233" } else { "#4A90D9" }
        );
        assert!(owner.pending_group_popup_action().is_none());
        assert!(owner.pending_tab_selection().is_none());
        assert_pair_receipts(&case, selection_last)?;
    }
    Ok(())
}

fn queue_pair(case: &mut Case, selection_last: bool) -> TestResult {
    let selection = TabStripProposalOperation::SelectTab(case.tabs[2].clone());
    let recolor = TabStripProposalOperation::RecolorGroup {
        group: case.groups[0].clone(),
        swatch: case.colors[0].clone(),
    };
    let pair = if selection_last {
        [recolor, selection]
    } else {
        [selection, recolor]
    };
    for (nonce, operation) in [1, 2].into_iter().zip(pair) {
        case.accepted(nonce, operation)?;
    }
    Ok(())
}

fn assert_pair_receipts(case: &Case, selection_last: bool) -> TestResult {
    let records = case.log.drain();
    let valid = match records.as_slice() {
        [
            WorkspaceTabOutcome::GroupQueued(_),
            WorkspaceTabOutcome::SelectionQueued(path),
            WorkspaceTabOutcome::Selection(_),
        ] => selection_last && path == &case.files[2],
        [
            WorkspaceTabOutcome::SelectionQueued(path),
            WorkspaceTabOutcome::GroupQueued(_),
            WorkspaceTabOutcome::Group(_),
        ] => !selection_last && path == &case.files[2],
        _ => false,
    };
    assert!(valid);
    Ok(())
}

#[test]
fn selection_load_failure_is_consumed_once_with_its_original_report() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::SelectTab(case.tabs[1].clone()),
    )?;
    assert_eq!(case.owner.borrow().view().raw_active_index, Some(0));
    case.advance_workspace_update()?;
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::SelectionQueued(path), WorkspaceTabOutcome::Selection(operation)
    ] if path == &case.files[1] && matches!(operation.outcome.outcome, crate::DocumentSelectionOutcome::RetainedUnloaded(_))));
    let after = case.snapshot()?;
    assert!(after.pending_tab_selection.is_none());
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}
