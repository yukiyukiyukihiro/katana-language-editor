use super::*;
use assertions::{assert_rejection, assert_unchanged};
use katana_ui_core::egui::text_command_surface::TabStripProposalPortError;

#[test]
fn changed_navigation_binding_rejects_old_tab_port() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.owner
        .borrow_mut()
        .select_document(&case.files[2], crate::SelectionIntent::Foreground)?
        .binding_epoch?;
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(
            1,
            TabStripProposalOperation::RequestClose(case.tabs[0].clone())
        ),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::BindingChanged);
    assert_unchanged(&case, &before)
}

#[test]
fn recreated_background_record_does_not_inherit_old_target() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.owner
        .borrow_mut()
        .force_close_document(2)?
        .binding_epoch?;
    case.owner
        .borrow_mut()
        .select_document(&case.files[2], crate::SelectionIntent::Background)?
        .binding_epoch?;
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(
            1,
            TabStripProposalOperation::RequestClose(case.tabs[2].clone())
        ),
        Err(TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::UnknownTarget);
    assert_unchanged(&case, &before)
}

#[test]
fn kuc_nonce_dedup_does_not_apply_another_tab_operation() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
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
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(1, TabStripProposalOperation::CloseAll),
        Err(TabStripProposalPortError::Duplicate)
    );
    assert!(case.log.drain().is_empty());
    assert_unchanged(&case, &before)?;
    assert!(!case.owner.borrow().view().documents[2].pinned);
    case.advance_workspace_update()?;
    assert_only_original_pin_applied(&case)
}

fn assert_only_original_pin_applied(case: &Case) -> TestResult {
    assert_eq!(case.owner.borrow().view().documents[0].path, case.files[2]);
    assert!(case.owner.borrow().view().documents[0].pinned);
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Pin(_)]
    ));
    Ok(())
}
