use super::*;
use katana_ui_core::egui::text_command_surface::{TabStripGroupPlacement, TabStripTabPlacement};

#[test]
fn unoffered_legacy_operations_cannot_replace_an_accepted_close_candidate() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(
        1,
        TabStripProposalOperation::RequestClose(case.tabs[2].clone()),
    )?;
    let identity = fixture::record_identity(&case, 2)?;
    assert!(matches!(case.log.drain().as_slice(),
        [WorkspaceTabOutcome::CloseQueued(record)] if *record == identity));
    let before = case.snapshot()?;
    let operations = unoffered_operations(&case);
    for (nonce, operation) in (2_u64..).zip(operations) {
        assert_eq!(
            case.forward(nonce, operation),
            Err(katana_ui_core::egui::text_command_surface::TabStripProposalPortError::Rejected)
        );
        assertions::assert_rejection(&case, WorkspaceTabRejection::OperationNotOffered);
        assertions::assert_unchanged(&case, &before)?;
    }
    case.advance_workspace_update()?;
    assert!(
        matches!(case.log.drain().as_slice(), [WorkspaceTabOutcome::Close(operation)]
        if matches!(&operation.outcome.outcome,
            crate::WorkspaceCloseOutcome::Closed { path: Some(path) } if path == &case.files[2]))
    );
    Ok(())
}

fn unoffered_operations(case: &Case) -> Vec<TabStripProposalOperation> {
    let mut operations = vec![
        TabStripProposalOperation::OpenOverflow,
        TabStripProposalOperation::ConfirmClose(case.tabs[0].clone()),
        TabStripProposalOperation::StartDrag(case.tabs[0].clone()),
        TabStripProposalOperation::FinishDrag {
            committed: true,
            destination: Some(TabStripTabPlacement::EndOfStrip),
        },
        TabStripProposalOperation::FinishDrag {
            committed: false,
            destination: None,
        },
        TabStripProposalOperation::CancelDrag,
        TabStripProposalOperation::HoverCollapsedGroup {
            group: case.groups[0].clone(),
        },
    ];
    operations.extend(tab_reorders(case));
    operations.extend(group_reorders(case));
    operations
}

fn tab_reorders(case: &Case) -> Vec<TabStripProposalOperation> {
    [
        TabStripTabPlacement::Before(case.tabs[2].clone()),
        TabStripTabPlacement::After(case.tabs[2].clone()),
        TabStripTabPlacement::InGroup(case.groups[0].clone()),
        TabStripTabPlacement::EndOfStrip,
        TabStripTabPlacement::NewGroup,
    ]
    .into_iter()
    .map(|destination| TabStripProposalOperation::ReorderTab {
        source: case.tabs[0].clone(),
        destination,
    })
    .collect()
}

fn group_reorders(case: &Case) -> Vec<TabStripProposalOperation> {
    [
        TabStripGroupPlacement::Before(case.groups[0].clone()),
        TabStripGroupPlacement::After(case.groups[0].clone()),
        TabStripGroupPlacement::EndOfStrip,
    ]
    .into_iter()
    .map(|destination| TabStripProposalOperation::ReorderGroup {
        source: case.groups[0].clone(),
        destination,
    })
    .collect()
}
