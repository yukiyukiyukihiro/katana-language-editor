#![cfg(test)]

use super::super::Snapshot;
use super::{Case, TabStripProposalOperation, TestResult, assertions};
use crate::{GroupLifecycleAction as Action, WorkspaceTabOutcome};

#[derive(Clone, Copy)]
pub(super) enum PopupInput {
    FirstColor,
    SecondColor,
    Ungroup,
    Close,
}

pub(super) fn operation(case: &Case, input: PopupInput) -> TabStripProposalOperation {
    let group = case.groups[0].clone();
    match input {
        PopupInput::FirstColor => TabStripProposalOperation::RecolorGroup {
            group,
            swatch: case.colors[0].clone(),
        },
        PopupInput::SecondColor => TabStripProposalOperation::RecolorGroup {
            group,
            swatch: case.colors[1].clone(),
        },
        PopupInput::Ungroup => TabStripProposalOperation::Ungroup(group),
        PopupInput::Close => TabStripProposalOperation::CloseGroup(group),
    }
}

fn action(input: PopupInput) -> Action {
    match input {
        PopupInput::FirstColor => Action::Recolor {
            id: "g".into(),
            color_hex: "#4A90D9".into(),
        },
        PopupInput::SecondColor => Action::Recolor {
            id: "g".into(),
            color_hex: "#D94A4A".into(),
        },
        PopupInput::Ungroup => Action::Ungroup { id: "g".into() },
        PopupInput::Close => Action::Close { id: "g".into() },
    }
}

pub(super) fn assert_pending(case: &Case, mut before: Snapshot, winner: PopupInput) -> TestResult {
    before.pending_popup_action = Some(action(winner));
    assertions::assert_unchanged(case, &before)
}

pub(super) fn assert_receipts(case: &Case, first: PopupInput, last: PopupInput) -> TestResult {
    let records = case.log.drain();
    let [
        WorkspaceTabOutcome::GroupQueued(queued_first),
        queued_last,
        WorkspaceTabOutcome::Group(applied),
    ] = records.as_slice()
    else {
        return Err(
            format!("expected two queued receipts and one actual apply: {records:?}").into(),
        );
    };
    assert_eq!(queued_first, &action(first));
    assert_last_receipt(queued_last, first, last);
    applied.binding_epoch?;
    let report = applied
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!report.attempts.is_empty());
    assert!(!report.has_failed());
    Ok(())
}

fn assert_last_receipt(receipt: &WorkspaceTabOutcome, first: PopupInput, last: PopupInput) {
    if rank(last) < rank(first) {
        assert!(matches!(receipt, WorkspaceTabOutcome::Unchanged));
    } else {
        assert!(
            matches!(receipt, WorkspaceTabOutcome::GroupQueued(actual) if actual == &action(last))
        );
    }
}

fn rank(input: PopupInput) -> u8 {
    match input {
        PopupInput::FirstColor | PopupInput::SecondColor => 0,
        PopupInput::Ungroup => 1,
        PopupInput::Close => 2,
    }
}

pub(super) fn assert_applied(case: &Case, winner: PopupInput) -> TestResult {
    let borrowed = case.owner.borrow();
    assert!(borrowed.pending_group_popup_action().is_none());
    let view = borrowed.view();
    match winner {
        PopupInput::FirstColor => assert_eq!(view.groups.groups()[0].color_hex, "#4A90D9"),
        PopupInput::SecondColor => assert_eq!(view.groups.groups()[0].color_hex, "#D94A4A"),
        PopupInput::Ungroup => {
            assert!(view.groups.groups().is_empty());
            assert_eq!(view.documents.len(), 3);
        }
        PopupInput::Close => {
            assert!(view.groups.groups().is_empty());
            assert_eq!(view.documents.len(), 2);
        }
    }
    drop(borrowed);
    let persisted = super::super::group_operations::persisted_session(case)?;
    match winner {
        PopupInput::FirstColor => assert_eq!(persisted["groups"][0]["color_hex"], "#4A90D9"),
        PopupInput::SecondColor => assert_eq!(persisted["groups"][0]["color_hex"], "#D94A4A"),
        PopupInput::Ungroup | PopupInput::Close => {
            assert_eq!(persisted["groups"], serde_json::Value::Array(Vec::new()))
        }
    }
    Ok(())
}
