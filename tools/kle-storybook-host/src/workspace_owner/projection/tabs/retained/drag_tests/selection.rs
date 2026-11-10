use super::support::{Case, TestResult};
use crate::WorkspaceTabOutcome;
use katana_ui_core::egui::text_command_surface::TabStripTabPlacement;

#[test]
fn higher_priority_slot_survives_drag_and_new_cut_revokes_queued_plan() -> TestResult {
    let mut case = Case::new()?;
    let mut first = case.issue()?;
    first.start(1)?;
    {
        let mut owner = case.owner.borrow_mut();
        owner.queue_tab_selection(case.path.clone());
        owner.pending_tab_action.phase =
            Some(crate::workspace_owner::pending_tab_action::TabActionPhase::TrailingClose);
    }
    first.finish(2, Some(TabStripTabPlacement::EndOfStrip))?;
    assert_eq!(
        case.owner.borrow().pending_tab_selection(),
        Some(case.path.as_path())
    );
    case.owner.borrow_mut().pending_tab_action = Default::default();
    let mut old = case.issue()?;
    old.start(3)?;
    old.finish(4, Some(TabStripTabPlacement::EndOfStrip))?;
    let mut new = case.issue()?;
    new.start(5)?;
    assert!(matches!(
        case.owner.borrow_mut().apply_pending_tab_action()?,
        Some(WorkspaceTabOutcome::Rejected(
            crate::WorkspaceTabRejection::OldProjection
        ))
    ));
    Ok(())
}
