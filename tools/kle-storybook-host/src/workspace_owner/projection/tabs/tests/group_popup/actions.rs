#![cfg(test)]

use super::{Scenario, TestResult};
use crate::{GroupLifecycleAction as Action, WorkspaceTabOutcome};

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Recolor,
    Ungroup,
    Close,
}

impl Operation {
    fn action(self) -> Action {
        match self {
            Self::Recolor => Action::Recolor {
                id: "g".into(),
                color_hex: "#D94A4A".into(),
            },
            Self::Ungroup => Action::Ungroup { id: "g".into() },
            Self::Close => Action::Close { id: "g".into() },
        }
    }
}

pub(super) fn assert_applied(scenario: &mut Scenario, operation: Operation) -> TestResult {
    assert_receipts(scenario, operation)?;
    assert_model(scenario, operation)?;
    assert_persisted(scenario, operation)?;
    assert_eq!(std::fs::read(&scenario.path)?, scenario.bytes);
    assert!(!scenario.provider.advance_workspace_update()?);
    scenario.refresh()?;
    assert!(scenario.log.drain().is_empty());
    Ok(())
}

fn assert_receipts(scenario: &Scenario, operation: Operation) -> TestResult {
    let records = scenario.log.drain();
    let [
        WorkspaceTabOutcome::GroupQueued(candidate),
        WorkspaceTabOutcome::Group(applied),
    ] = records.as_slice()
    else {
        return Err(format!("expected one queued and one applied operation: {records:?}").into());
    };
    assert_eq!(candidate, &operation.action());
    applied.binding_epoch?;
    let report = applied
        .outcome
        .as_ref()
        .map_err(|error| error.to_string())?;
    assert!(!report.attempts.is_empty());
    assert!(!report.has_failed());
    Ok(())
}

fn assert_model(scenario: &Scenario, operation: Operation) -> TestResult {
    let borrowed = scenario.owner.borrow();
    let view = borrowed.view();
    assert!(borrowed.pending_group_popup_action().is_none());
    match operation {
        Operation::Recolor => {
            assert_eq!(view.groups.groups()[0].name, "demo");
            assert_eq!(view.groups.groups()[0].color_hex, "#D94A4A");
            assert_eq!(view.documents.len(), 3);
        }
        Operation::Ungroup => {
            assert!(view.groups.groups().is_empty());
            assert_eq!(view.documents.len(), 3);
        }
        Operation::Close => {
            assert!(view.groups.groups().is_empty());
            assert_eq!(view.documents.len(), 2);
        }
    }
    Ok(())
}

fn assert_persisted(scenario: &Scenario, operation: Operation) -> TestResult {
    let root = scenario.path.parent().ok_or("fixture root missing")?;
    let path = scenario
        .owner
        .borrow()
        .context
        .store
        .workspace_state_path(root)?;
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
    match operation {
        Operation::Recolor => {
            assert_eq!(saved["groups"][0]["name"], "demo");
            assert_eq!(saved["groups"][0]["color_hex"], "#D94A4A");
        }
        Operation::Ungroup | Operation::Close => {
            assert_eq!(saved["groups"], serde_json::Value::Array(Vec::new()));
        }
    }
    Ok(())
}
