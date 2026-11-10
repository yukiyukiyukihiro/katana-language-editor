use super::*;

#[test]
fn collapse_is_queued_then_persisted_once() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let before = case.snapshot()?;
    let files = before.files.clone();
    case.accepted(1, collapse_operation(&case, true))?;
    assert_queued_snapshot(&case, before)?;
    case.advance_workspace_update()?;
    assert_collapsed_persisted(&case)?;
    let after = case.snapshot()?;
    assert_ne!(after.files.last(), files.last());
    assert_eq!(&after.files[..case.files.len()], &files[..case.files.len()]);
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::ToggleCollapse { id }),
        WorkspaceTabOutcome::Group(_),
    ] if id == "g"));
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

#[test]
fn collapse_and_popup_share_the_ordered_pending_slot() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(1, collapse_operation(&case, true))?;
    case.accepted(
        2,
        TabStripProposalOperation::RecolorGroup {
            group: case.groups[0].clone(),
            swatch: case.colors[0].clone(),
        },
    )?;
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::ToggleCollapse { id: a }),
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::Recolor { id: b, color_hex }),
    ] if a == "g" && b == "g" && color_hex == "#4A90D9"));
    case.advance_workspace_update()?;
    assert_recolor_only(&case)
}

fn assert_recolor_only(case: &Case) -> TestResult {
    let owner = case.owner.borrow();
    assert!(!owner.view().groups.groups()[0].collapsed);
    assert_eq!(owner.view().groups.groups()[0].color_hex, "#4A90D9");
    drop(owner);
    assert_eq!(
        group_operations::persisted_session(case)?["groups"][0]["collapsed"],
        false
    );
    assert_eq!(
        group_operations::persisted_session(case)?["groups"][0]["color_hex"],
        "#4A90D9"
    );
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Group(_)]
    ));
    Ok(())
}

#[test]
fn current_value_noop_preserves_pending_popup_action() -> TestResult {
    let (mut case, action) = case_with_changed_collapse()?;
    let before = case.snapshot()?;
    case.accepted(1, collapse_operation(&case, true))?;
    assert_eq!(before.pending_popup_action, Some(action));
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Unchanged]
    ));
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    assert_eq!(
        case.owner.borrow().view().groups.groups()[0].name,
        "pending name"
    );
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Group(_)]
    ));
    Ok(())
}

fn case_with_changed_collapse() -> TestResult<(Case, crate::GroupLifecycleAction)> {
    let case = Case::new(Some(0), false)?;
    let action = crate::GroupLifecycleAction::Rename {
        id: "g".into(),
        name: "pending name".into(),
    };
    case.owner
        .borrow_mut()
        .queue_group_popup_action(action.clone())?;
    {
        let mut owner = case.owner.borrow_mut();
        let mut groups = owner.context.groups.groups().to_vec();
        groups[0].collapsed = true;
        owner.context.groups = crate::TextTabGroups::new(groups);
    }
    Ok((case, action))
}

fn collapse_operation(case: &Case, collapsed: bool) -> TabStripProposalOperation {
    TabStripProposalOperation::SetGroupCollapsed {
        group: case.groups[0].clone(),
        collapsed,
    }
}

fn assert_queued_snapshot(case: &Case, mut before: Snapshot) -> TestResult {
    before.pending_popup_action =
        Some(crate::GroupLifecycleAction::ToggleCollapse { id: "g".into() });
    assertions::assert_unchanged(case, &before)
}

fn assert_collapsed_persisted(case: &Case) -> TestResult {
    assert!(case.owner.borrow().view().groups.groups()[0].collapsed);
    assert_eq!(
        group_operations::persisted_session(case)?["groups"][0]["collapsed"],
        true
    );
    Ok(())
}
