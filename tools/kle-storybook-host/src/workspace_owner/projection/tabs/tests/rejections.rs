use super::*;
use assertions::{assert_rejection, assert_unchanged};

#[test]
fn wrong_correlation_is_rejected_without_owner_or_filesystem_changes() -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    let before = case.snapshot()?;
    assert_eq!(
        case.handle.forward_once(TabStripProposal::new(
            1,
            katana_ui_core::egui::text_command_surface::TabStripCorrelation::from_opaque_bytes(
                b"wrong",
            ),
            TabStripProposalOperation::SelectTab(case.tabs[1].clone()),
        )),
        Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::WrongCorrelation);
    assert_unchanged(&case, &before)
}

#[test]
fn unknown_target_is_rejected_without_owner_or_filesystem_changes() -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(
            1,
            TabStripProposalOperation::SelectTab(
                katana_ui_core::egui::text_command_surface::TabStripTabTarget::from_opaque_bytes(
                    b"unknown",
                ),
            ),
        ),
        Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::UnknownTarget);
    assert_unchanged(&case, &before)
}

#[test]
fn stale_projection_revision_is_rejected_without_owner_or_filesystem_changes() -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    case.owner.borrow_mut().projection.revision += 1;
    let before = case.snapshot()?;
    assert_eq!(
        case.forward(
            1,
            TabStripProposalOperation::SelectTab(case.tabs[1].clone()),
        ),
        Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
    );
    assert_rejection(&case, WorkspaceTabRejection::OldProjection);
    assert_unchanged(&case, &before)
}

#[test]
fn owner_borrow_refusal_preserves_state_and_files() -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    let before = case.snapshot()?;
    let owner = Rc::clone(&case.owner);
    let borrowed = owner.borrow_mut();
    assert_eq!(
        case.forward(
            1,
            TabStripProposalOperation::SelectTab(case.tabs[1].clone()),
        ),
        Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
    );
    drop(borrowed);
    assert_rejection(&case, WorkspaceTabRejection::OwnerBorrow);
    assert_unchanged(&case, &before)
}

#[test]
fn host_borrow_refusal_preserves_state_and_files() -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    let before = case.snapshot()?;
    let host = case
        .owner
        .borrow()
        .coordinator
        .active_host()
        .ok_or("active host missing")?
        .shared();
    let borrowed = host.borrow_mut();
    assert_eq!(
        case.forward(
            1,
            TabStripProposalOperation::RequestClose(case.tabs[0].clone()),
        ),
        Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
    );
    drop(borrowed);
    assert_rejection(&case, WorkspaceTabRejection::HostBorrow);
    assert_unchanged(&case, &before)
}

#[test]
fn expired_owner_is_rejected() -> TestResult {
    let case = Case::new(Some(0), false)?;
    let Case {
        owner,
        mut handle,
        correlation,
        tabs,
        log,
        ..
    } = case;
    drop(owner);
    assert_eq!(
        handle.forward_once(TabStripProposal::new(
            1,
            correlation,
            TabStripProposalOperation::SelectTab(tabs[1].clone()),
        )),
        Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
    );
    let mut records = log.drain();
    assert!(matches!(
        records.pop(),
        Some(WorkspaceTabOutcome::Rejected(
            WorkspaceTabRejection::OwnerDropped
        ))
    ));
    assert!(records.is_empty());
    Ok(())
}
