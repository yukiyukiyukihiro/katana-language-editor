#![cfg(test)]

use super::super::{Scenario, TestResult};
use crate::{ActiveDocumentView, DocumentSelectionOutcome, WorkspaceTabOutcome};
use std::path::PathBuf;

pub(super) fn advance_once(scenario: &mut Scenario, disk: &[(PathBuf, Vec<u8>)]) -> TestResult {
    assert!(scenario.provider.advance_workspace_update()?);
    assert_applied_state(scenario)?;
    assert_selection_receipt(scenario)?;
    super::files::assert_unchanged(scenario, disk)?;
    assert!(!scenario.provider.advance_workspace_update()?);
    assert!(scenario.log.drain().is_empty());
    super::files::assert_unchanged(scenario, disk)
}

fn assert_applied_state(scenario: &Scenario) -> TestResult {
    super::setup::assert_document_order(scenario)?;
    super::setup::assert_pin_flags(scenario)?;
    let owner = scenario.owner.borrow();
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(2));
    assert!(matches!(&view.active, ActiveDocumentView::Text { path, .. }
        if path == &scenario.path.with_file_name("b.md")));
    assert!(owner.pending_tab_selection().is_none());
    assert!(owner.pending_tab_pin().is_none());
    super::files::assert_active_body(scenario, &scenario.path.with_file_name("b.md"))?;
    Ok(())
}

fn assert_selection_receipt(scenario: &Scenario) -> TestResult {
    let outcomes = scenario.log.drain();
    let [WorkspaceTabOutcome::Selection(operation)] = outcomes.as_slice() else {
        return Err(format!("unexpected applied root outcomes: {outcomes:?}").into());
    };
    operation.binding_epoch?;
    assert!(matches!(
        &operation.outcome.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    Ok(())
}
