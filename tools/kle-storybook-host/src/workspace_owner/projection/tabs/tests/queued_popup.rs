#![cfg(test)]

use super::{Case, TabStripProposalOperation, TestResult, assertions, fixture};
use crate::{GroupLifecycleAction as Action, WorkspaceTabOutcome, WorkspaceTabRejection};
use std::rc::Rc;

mod support;
use PopupInput::{Close, FirstColor, SecondColor, Ungroup};
use support::{PopupInput, assert_applied, assert_pending, assert_receipts, operation};

#[test]
fn raw_popup_pairs_queue_without_effect_and_apply_only_the_fixed_winner() -> TestResult {
    for (first, last, winner) in [
        (FirstColor, FirstColor, FirstColor),
        (FirstColor, Ungroup, Ungroup),
        (FirstColor, Close, Close),
        (Ungroup, FirstColor, Ungroup),
        (Ungroup, Ungroup, Ungroup),
        (Ungroup, Close, Close),
        (Close, FirstColor, Close),
        (Close, Ungroup, Close),
        (Close, Close, Close),
    ] {
        assert_pair(first, last, winner)?;
    }
    Ok(())
}

fn assert_pair(first: PopupInput, last: PopupInput, winner: PopupInput) -> TestResult {
    let mut case = Case::new(Some(0), true)?;
    let before = case.snapshot()?;
    let document_bytes = before.files[..case.files.len()].to_vec();
    case.accepted(1, operation(&case, first))?;
    case.accepted(2, operation(&case, last))?;
    assert_pending(&case, before, winner)?;
    case.advance_workspace_update()?;
    assert_receipts(&case, first, last)?;
    assert_applied(&case, winner)?;
    assert_eq!(
        &case.snapshot()?.files[..case.files.len()],
        document_bytes.as_slice()
    );
    let after = case.snapshot()?;
    assert!(
        !crate::WorkspaceLeaseProvider::new(Rc::clone(&case.owner)).advance_workspace_update()?
    );
    assert!(case.log.drain().is_empty());
    assertions::assert_unchanged(&case, &after)
}

#[test]
fn same_kind_raw_popup_candidates_keep_the_last_payload() -> TestResult {
    assert_pair(FirstColor, SecondColor, SecondColor)?;
    assert_pair(SecondColor, FirstColor, FirstColor)
}

#[test]
fn unchanged_color_notification_does_not_displace_a_pending_rename() -> TestResult {
    let mut case = current_first_color_case()?;
    let rename = Action::Rename {
        id: "g".into(),
        name: "pending name".into(),
    };
    case.owner
        .borrow_mut()
        .queue_group_popup_action(rename.clone())?;
    let before = case.snapshot()?;
    case.accepted(1, operation(&case, PopupInput::FirstColor))?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Unchanged]
    ));
    assertions::assert_unchanged(&case, &before)?;
    case.advance_workspace_update()?;
    let borrowed = case.owner.borrow();
    assert_eq!(borrowed.view().groups.groups()[0].name, "pending name");
    assert_eq!(borrowed.view().groups.groups()[0].color_hex, "#4A90D9");
    assert!(borrowed.pending_group_popup_action().is_none());
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Group(_)]
    ));
    Ok(())
}

fn current_first_color_case() -> TestResult<Case> {
    fixture::case_with_setup(Some(0), false, |owner| {
        let mut groups = owner.context.groups.groups().to_vec();
        groups[0].color_hex = "#4A90D9".into();
        owner.context.groups = crate::TextTabGroups::new(groups);
        Ok(())
    })
}

#[test]
fn rejected_raw_notification_keeps_the_already_queued_operation() -> TestResult {
    let mut case = Case::new(Some(0), false)?;
    case.accepted(1, operation(&case, PopupInput::FirstColor))?;
    let before = case.snapshot()?;
    let unknown =
        katana_ui_core::egui::text_command_surface::TabStripGroupTarget::from_opaque_bytes(
            b"unknown",
        );
    assert!(
        case.forward(2, TabStripProposalOperation::Ungroup(unknown))
            .is_err()
    );
    assertions::assert_unchanged(&case, &before)?;
    assert!(matches!(case.log.drain().as_slice(), [
        WorkspaceTabOutcome::GroupQueued(Action::Recolor { id, color_hex }),
        WorkspaceTabOutcome::Rejected(WorkspaceTabRejection::UnknownTarget),
    ] if id == "g" && color_hex == "#4A90D9"));
    case.advance_workspace_update()?;
    assert_applied(&case, PopupInput::FirstColor)?;
    assert!(matches!(
        case.log.drain().as_slice(),
        [WorkspaceTabOutcome::Group(_)]
    ));
    Ok(())
}
