use super::*;

#[test]
fn mounted_pin_reports_desired_state_and_group_collapse_is_reported() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    assert_mounted_pin_report(&mut case)?;
    assert_group_collapse_report(&mut case)?;
    Ok(())
}

fn assert_mounted_pin_report(case: &mut Case) -> TestResult {
    assert!(!case.owner.borrow().view().documents[2].pinned);
    case.accepted(
        1,
        TabStripProposalOperation::SetPinned {
            tab: case.tabs[2].clone(),
            pinned: true,
        },
    )?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::PinQueued(2)]
    ));
    assert!(!case.owner.borrow().view().documents[2].pinned);
    advance_pin_preserving_binding(case)?;
    assert_eq!(case.owner.borrow().view().documents[0].path, case.files[2]);
    assert!(case.owner.borrow().view().documents[0].pinned);
    assert_applied_pin_report(case)
}

fn assert_applied_pin_report(case: &Case) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::Pin(WorkspaceOperation {
            outcome,
            binding_epoch,
        }),
    ] = records.as_slice()
    else {
        return Err("pin report missing after workspace update".into());
    };
    assert_eq!(*binding_epoch, Ok(0));
    assert_eq!(outcome.pinned, Some(true));
    Ok(())
}

fn assert_group_collapse_report(case: &mut Case) -> TestResult {
    case.accepted(
        2,
        TabStripProposalOperation::SetGroupCollapsed {
            group: case.groups[0].clone(),
            collapsed: true,
        },
    )?;
    case.advance_workspace_update()?;
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::GroupQueued(crate::GroupLifecycleAction::ToggleCollapse { id }),
        WorkspaceTabOutcome::Group(operation),
    ] = records.as_slice()
    else {
        return Err("group collapse receipt pair missing".into());
    };
    assert_eq!(id, "g");
    assert_eq!(operation.binding_epoch, Ok(1));
    let report = operation
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!report.attempts.is_empty());
    assert!(case.owner.borrow().view().groups.groups()[0].collapsed);
    Ok(())
}
