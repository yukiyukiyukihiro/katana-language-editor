use super::*;
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use assertions::{assert_rejection, assert_unchanged};
use std::path::Path;

#[test]
fn virtual_tab_rejects_pin_and_membership_proposals_without_writes() -> TestResult {
    for operation in [0, 1, 2, 3] {
        let mut case = virtual_case()?;
        let before = case.snapshot()?;
        let proposal = operation_for(&case, operation);
        assert_eq!(
            case.forward(1, proposal),
            Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
        );
        assert_rejection(&case, WorkspaceTabRejection::OperationNotOffered);
        assert_unchanged(&case, &before)?;
    }
    Ok(())
}

fn virtual_case() -> TestResult<Case> {
    fixture::case_with_setup(None, false, |owner| {
        let mut registry = crate::TextDocumentRegistry::new();
        Records::push(
            &mut registry,
            Path::new("Katana://Guide.md"),
            false,
            Payload::Unloaded,
        );
        Records::active(&mut registry, None);
        owner.coordinator = crate::WorkspaceNavigationCoordinator::owner_test_registry(registry);
        Ok(())
    })
}

fn operation_for(case: &Case, operation: u8) -> TabStripProposalOperation {
    let target = case.tabs[0].clone();
    match operation {
        0 => TabStripProposalOperation::SetPinned {
            tab: target,
            pinned: true,
        },
        1 => TabStripProposalOperation::MoveTabToGroup {
            tab: target,
            group: case.groups[0].clone(),
        },
        3 => TabStripProposalOperation::CreateGroup(target),
        _ => TabStripProposalOperation::RemoveFromGroup(target),
    }
}
