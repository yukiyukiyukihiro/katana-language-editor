#![cfg(test)]

use super::super::{Scenario, TestResult, drive};
use super::files::DiskSnapshot;
use crate::{ActiveDocumentView, DocumentSelectionOutcome, SelectionIntent, WorkspaceCloseOutcome};
use katana_language_editor::HostProjectionProvider;

pub(super) fn prepare(scenario: &mut Scenario) -> TestResult<DiskSnapshot> {
    close_missing(scenario)?;
    open_c_pin_then_select_a(scenario)?;
    assert_prepared_layout(scenario)?;
    super::files::snapshot(scenario.path.parent().ok_or("fixture root missing")?)
}

fn close_missing(scenario: &mut Scenario) -> TestResult {
    let closed = scenario.owner.borrow_mut().force_close_document(1)?;
    closed.binding_epoch?;
    assert!(
        matches!(closed.outcome.outcome, WorkspaceCloseOutcome::Closed { path: Some(path) }
        if path == scenario.path.with_file_name("missing.md"))
    );
    Ok(())
}

fn open_c_pin_then_select_a(scenario: &mut Scenario) -> TestResult {
    let c_path = scenario.path.with_file_name("c.md");
    let opened = scenario
        .owner
        .borrow_mut()
        .select_document(&c_path, SelectionIntent::Foreground)?;
    opened.binding_epoch?;
    assert!(matches!(
        opened.outcome.outcome,
        DocumentSelectionOutcome::OpenedText
    ));
    let pinned = scenario.owner.borrow_mut().toggle_pin(2)?;
    pinned.binding_epoch?;
    assert_eq!(pinned.outcome.pinned, Some(true));
    let selected = scenario
        .owner
        .borrow_mut()
        .select_document(&scenario.path, SelectionIntent::Foreground)?;
    selected.binding_epoch?;
    assert!(matches!(
        selected.outcome.outcome,
        DocumentSelectionOutcome::ReusedText
    ));
    Ok(())
}

pub(super) fn assert_prepared_layout(scenario: &Scenario) -> TestResult {
    assert_document_order(scenario)?;
    assert_pin_flags(scenario)?;
    let owner = scenario.owner.borrow();
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(1));
    assert!(
        matches!(&view.active, ActiveDocumentView::Text { path, .. } if path == &scenario.path)
    );
    super::files::assert_active_body(scenario, &scenario.path)?;
    Ok(())
}

pub(super) fn assert_document_order(scenario: &Scenario) -> TestResult {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    let expected = [
        scenario.path.with_file_name("c.md"),
        scenario.path.clone(),
        scenario.path.with_file_name("b.md"),
    ];
    assert_eq!(
        view.documents
            .iter()
            .map(|doc| &doc.path)
            .collect::<Vec<_>>(),
        expected.iter().collect::<Vec<_>>()
    );
    Ok(())
}

pub(super) fn assert_pin_flags(scenario: &Scenario) -> TestResult {
    let owner = scenario.owner.borrow();
    let view = owner.view();
    assert_eq!(
        view.documents
            .iter()
            .map(|doc| doc.pinned)
            .collect::<Vec<_>>(),
        [true, false, false]
    );
    Ok(())
}

pub(super) fn synchronize(scenario: &mut Scenario) -> TestResult<egui::accesskit::TreeUpdate> {
    let lease = scenario
        .provider
        .synchronize_lease()
        .map_err(|error| format!("refresh: {error:?}"))?;
    scenario
        .root
        .synchronize_with_lease(lease)
        .map_err(|error| error.to_string())?;
    let output = drive(&scenario.context, &mut scenario.root, Vec::new())?;
    output
        .platform_output
        .accesskit_update
        .ok_or_else(|| "missing real AccessKit tree".into())
}
