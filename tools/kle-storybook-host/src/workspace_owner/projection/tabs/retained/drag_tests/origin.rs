use super::support::{Case, TestResult};
use crate::{WorkspaceTabOutcome, WorkspaceTabRejection};
use katana_ui_core::egui::text_command_surface::{
    TabStripProposalOrigin, TabStripProposalPortError,
};

#[test]
fn missing_or_non_tab_body_origin_cannot_start_or_rearm_drag() -> TestResult {
    for origin in [
        None,
        Some(TabStripProposalOrigin::Navigation),
        Some(TabStripProposalOrigin::GroupPopup),
        Some(TabStripProposalOrigin::DragTerminal),
        Some(TabStripProposalOrigin::TrailingControl),
    ] {
        reject_origin(origin)?;
    }
    Ok(())
}

fn reject_origin(origin: Option<TabStripProposalOrigin>) -> TestResult {
    let mut case = Case::new()?;
    let mut port = case.issue()?;
    let generation = case.owner.borrow().tab_model_generation();
    let settings = std::fs::read(&case.settings)?;
    assert_eq!(
        port.start_with_origin_result(1, origin),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::WrongCorrelation);
    assert_eq!(
        port.start_result(2),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::OperationNotOffered);
    assert_eq!(case.owner.borrow().tab_model_generation(), generation);
    assert!(case.owner.borrow().last_accepted_tab_drag_cut.is_none());
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_tab_action()?
            .is_none()
    );
    assert_eq!(std::fs::read(&case.settings)?, settings);
    assert_eq!(std::fs::read_to_string(&case.path)?, "file 0\n");
    Ok(())
}

fn assert_rejection(case: &Case, expected: WorkspaceTabRejection) {
    assert!(
        matches!(case.last(), Some(WorkspaceTabOutcome::Rejected(actual)) if actual == expected)
    );
}
