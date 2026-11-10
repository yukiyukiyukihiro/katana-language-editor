use super::*;
use assertions::{assert_rejection, assert_unchanged};

#[test]
fn unmounted_confirmation_cannot_be_forced_through_tab_proposal() -> TestResult {
    for pending in [false, true] {
        let mut case = fixture::case_with_setup(Some(0), true, |owner| {
            if pending {
                owner.request_close_document(0)?;
            }
            Ok(())
        })?;
        assert_eq!(
            case.owner.borrow().pending_close_request().is_some(),
            pending
        );
        let before = case.snapshot()?;
        assert_eq!(
            case.forward(
                1,
                TabStripProposalOperation::ConfirmClose(case.tabs[0].clone())
            ),
            Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
        );
        assert_rejection(&case, WorkspaceTabRejection::OperationNotOffered);
        assert_unchanged(&case, &before)?;
    }
    Ok(())
}
