use super::*;

#[path = "membership_queue/competition.rs"]
mod competition;
#[path = "membership_queue/group_generation.rs"]
mod group_generation;

fn queue_add(case: &mut Case) -> TestResult {
    case.accepted(
        1,
        TabStripProposalOperation::MoveTabToGroup {
            tab: case.tabs[2].clone(),
            group: case.groups[0].clone(),
        },
    )
}

#[test]
fn addition_defers_all_state_then_applies_once_with_original_save_and_open_report() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let mut before = case.snapshot()?;
    before.pending_tab_group_add = Some(("g".into(), case.files[2].clone()));
    queue_add(&mut case)?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_added(&case)?;
    let saved = group_operations::persisted_session(&case)?;
    assert_eq!(
        saved["groups"][0]["members"],
        serde_json::json!([
            case.files[0].to_string_lossy(),
            case.files[2].to_string_lossy()
        ])
    );
    assert_once(&case)
}

fn assert_added(case: &Case) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::MembershipQueued { group, path },
        WorkspaceTabOutcome::Membership(operation),
    ] = records.as_slice()
    else {
        return Err("membership receipt pair missing".into());
    };
    assert_eq!(group, "g");
    assert_eq!(path, &case.files[2]);
    operation.binding_epoch?;
    let report = &operation.outcome;
    assert!(report.to_open.is_empty());
    assert!(report.first.is_none());
    assert!(report.enqueued.is_empty());
    assert!(
        report
            .save_before_open
            .as_ref()
            .is_ok_and(|save| !save.has_failed())
    );
    Ok(())
}

fn assert_once(case: &Case) -> TestResult {
    let after = case.snapshot()?;
    assert!(after.pending_tab_group_add.is_none());
    assert!(after.pending_tab_group_removal.is_none());
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(case, &after)
}

#[test]
fn vanished_destination_rejects_queued_add_without_further_model_or_save_changes() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    queue_add(&mut case)?;
    let operation = case
        .owner
        .borrow_mut()
        .apply_group_lifecycle(crate::GroupLifecycleAction::Ungroup { id: "g".into() })?;
    operation.binding_epoch?;
    assert!(!operation.outcome?.has_failed());
    let mut before = case.snapshot()?;
    before.pending_tab_group_add = None;
    case.advance_workspace_update()?;
    assert!(
        matches!(case.log.drain().as_slice(), [WorkspaceTabOutcome::MembershipQueued { group, path },
        WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::UnknownTarget)] if group == "g" && path == &case.files[2])
    );
    assertions::assert_unchanged(&case, &before)?;
    assert_once(&case)
}

#[test]
fn removal_defers_all_state_then_cleans_empty_groups_once() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let mut before = case.snapshot()?;
    before.pending_tab_group_removal = Some(case.files[0].clone());
    case.accepted(
        1,
        TabStripProposalOperation::RemoveFromGroup(case.tabs[0].clone()),
    )?;
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert!(case.snapshot()?.groups.is_empty());
    assert_eq!(case.snapshot()?.documents, before.documents);
    assert_eq!(
        group_operations::persisted_session(&case)?["groups"],
        serde_json::json!([])
    );
    assert_eq!(
        &case.snapshot()?.files[..case.files.len()],
        &before.files[..case.files.len()]
    );
    assert!(
        matches!(case.log.drain().as_slice(), [WorkspaceTabOutcome::MembershipRemovalQueued(path),
        WorkspaceTabOutcome::Group(operation)] if path == &case.files[0] && operation.outcome.as_ref().is_ok_and(|save| !save.has_failed()))
    );
    assert_once(&case)
}

#[test]
fn rejected_popup_and_group_only_consumer_preserve_add_request() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    queue_add(&mut case)?;
    let before = case.snapshot()?;
    let action = crate::GroupLifecycleAction::RemoveMember {
        path: case.files[0].clone(),
    };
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
    assert_added(&case)
}
