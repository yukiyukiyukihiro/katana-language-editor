use super::*;
use crate::WorkspaceCloseOutcome;
use assertions::{assert_rejection, assert_unchanged};
use std::fs;

#[test]
fn previous_and_next_wrap_in_raw_document_order() -> TestResult {
    for (active, operation, expected) in [
        (Some(0), TabStripProposalOperation::SelectPrevious, Some(2)),
        (Some(2), TabStripProposalOperation::SelectNext, Some(0)),
    ] {
        let mut case = Case::new(active, false)?;
        case.accepted(1, operation)?;
        assert_eq!(case.owner.borrow().view().raw_active_index, active);
        assert!(matches!(
            case.log.drain().as_slice(),
            [WorkspaceTabOutcome::SelectionQueued(_)]
        ));
        case.advance_workspace_update()?;
        assert_eq!(case.owner.borrow().view().raw_active_index, expected);
        assert!(matches!(
            case.log.drain().as_slice(),
            [WorkspaceTabOutcome::Selection(crate::WorkspaceOperation {
                outcome: crate::DocumentSelectionReport { .. },
                ..
            })]
        ));
    }
    Ok(())
}

#[path = "navigation/next_uses_raw_order_not_group_view_or_collapsed_membership.rs"]
mod raw_order;

#[test]
fn navigation_without_active_document_is_unchanged() -> TestResult {
    let mut case = Case::new(None, false)?;
    let before = case.snapshot()?;
    case.accepted(1, TabStripProposalOperation::SelectNext)?;
    assert_unchanged(&case, &before)?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Unchanged]
    ));
    Ok(())
}

#[test]
fn navigation_is_not_offered_for_zero_or_one_open_document() -> TestResult {
    for open in [0, 1] {
        let mut case = fixture::case_with_setup(Some(0), false, |owner| {
            while owner.coordinator.registry_for_owner().open_count() > open {
                owner.force_close_document(0)?;
            }
            Ok(())
        })?;
        let before = case.snapshot()?;
        assert_eq!(
            case.forward(1, TabStripProposalOperation::SelectPrevious),
            Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
        );
        assert_rejection(&case, WorkspaceTabRejection::OperationNotOffered);
        assert_unchanged(&case, &before)?;
    }
    Ok(())
}

#[test]
fn restore_is_not_offered_without_closed_history() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(1, TabStripProposalOperation::RestoreClosed),
        Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::OperationNotOffered);
    assert_unchanged(&case, &before)
}

#[path = "navigation/restore_load_failure_consumes_history_and_preserves_original_bytes.rs"]
mod failed_restore;
#[path = "navigation/restore_closed_preserves_pinned_state_and_disk_bytes.rs"]
mod pinned_restore;
