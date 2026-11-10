use super::support::{Case, TestResult};
use crate::WorkspaceTabOutcome;
use katana_ui_core::egui::text_command_surface::TabStripTabPlacement;

#[test]
fn before_and_after_use_issued_visible_occurrences() -> TestResult {
    for after in [false, true] {
        let mut case = Case::new()?;
        let mut port = case.issue()?;
        let target = port.second();
        port.start(1)?;
        let destination = if after {
            TabStripTabPlacement::After(target)
        } else {
            TabStripTabPlacement::Before(target)
        };
        port.finish(2, Some(destination))?;
        assert!(matches!(
            case.last(),
            Some(WorkspaceTabOutcome::ReorderQueued)
        ));
        assert!(matches!(
            case.owner.borrow_mut().apply_pending_tab_action()?,
            Some(WorkspaceTabOutcome::ReorderReport(_))
        ));
    }
    Ok(())
}

#[test]
fn same_position_noop_preserves_existing_slot() -> TestResult {
    let mut case = Case::new()?;
    case.owner.borrow_mut().context.groups = crate::TextTabGroups::new(Vec::new());
    let mut port = case.issue()?;
    let target = port.target();
    port.start(1)?;
    case.owner
        .borrow_mut()
        .queue_tab_selection(case.path.clone());
    port.finish(2, Some(TabStripTabPlacement::Before(target)))?;
    assert_eq!(
        case.owner.borrow().pending_tab_selection(),
        Some(case.path.as_path())
    );
    assert!(matches!(case.last(), Some(WorkspaceTabOutcome::Unchanged)));
    Ok(())
}

#[test]
fn group_leading_boundary_preserves_position_but_removes_membership() -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    let target = port.target();
    let settings = std::fs::read(&case.settings)?;
    port.start(1)?;
    port.finish(2, Some(TabStripTabPlacement::Before(target)))?;
    assert!(matches!(
        case.last(),
        Some(WorkspaceTabOutcome::ReorderQueued)
    ));
    assert_same_position_applied(&case)?;
    let owner = case.owner.borrow();
    assert_eq!(owner.view().documents[0].path, case.path);
    assert_eq!(owner.view().raw_active_index, Some(0));
    assert!(owner.context.groups.groups().is_empty());
    assert_ne!(std::fs::read(&case.settings)?, settings);
    assert_eq!(std::fs::read_to_string(&case.path)?, "file 0\n");
    Ok(())
}

fn assert_same_position_applied(case: &Case) -> TestResult {
    let result = case.owner.borrow_mut().apply_pending_tab_action()?;
    let Some(WorkspaceTabOutcome::ReorderReport(operation)) = result else {
        return Err("expected group-boundary reorder report".into());
    };
    operation.binding_epoch?;
    let report = operation.outcome?;
    assert_eq!(
        report.model_outcome,
        crate::TextReorderOutcome::SamePositionProcessed
    );
    assert!(!report.persistence?.has_failed());
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    Ok(())
}
