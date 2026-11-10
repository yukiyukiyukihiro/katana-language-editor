use super::{Fixture, TestResult, WorkspaceDialogOutcome, WorkspaceSearchDialog};
use super::{event, labels, markdown_target, mode, prepare_markdown_search};
use crate::{
    ActiveDocumentView, DocumentSelectionError, DocumentSelectionOutcome, HostError, StorageError,
    WorkspaceSearchEntry, WorkspaceViewMode,
};
use katana_language_editor::markdown::MarkdownOperation;
use katana_ui_core::egui::text_command_surface::SelectionDialogOperation;

#[test]
fn markdown_result_load_failure_keeps_document_and_applies_jump_effects() -> TestResult {
    let mut fixture = Fixture::new()?;
    let existing = fixture.snapshot.root.join("source.md");
    let target = fixture.snapshot.root.join("invalid-after-search.md");
    std::fs::write(&target, "first line\nneedle in the indexed file\n")?;
    fixture.snapshot.tree = vec![WorkspaceSearchEntry::File(target.clone())];
    let before = open_modified_document(&mut fixture, &existing)?;
    let mut dialog = WorkspaceSearchDialog::default();
    prepare_markdown_search(&mut fixture, &mut dialog)?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    std::fs::write(&target, [0xff, 0xfe])?;
    select_unreadable_markdown_result(&mut fixture, &mut dialog, &target)?;
    assert_failed_markdown_jump(&fixture, &existing, &before);
    Ok(())
}

fn open_modified_document(
    fixture: &mut Fixture,
    existing: &std::path::Path,
) -> TestResult<crate::DocumentState> {
    let opened = fixture
        .owner
        .select_document(existing, crate::SelectionIntent::Foreground)?;
    opened.binding_epoch?;
    let host = fixture
        .owner
        .coordinator
        .active_host()
        .ok_or("missing existing host")?;
    host.shared()
        .borrow_mut()
        .apply_operation(MarkdownOperation::Heading1)?;
    let before = host.state();
    fixture.owner.coordinator.set_search_modal_open(true);
    fixture
        .owner
        .coordinator
        .set_active_view_mode(WorkspaceViewMode::PreviewOnly);
    Ok(before)
}

fn select_unreadable_markdown_result(
    fixture: &mut Fixture,
    dialog: &mut WorkspaceSearchDialog,
    target: &std::path::Path,
) -> TestResult {
    let outcome = dialog.apply_frame(
        &mut fixture.owner,
        &[event(
            3,
            SelectionDialogOperation::ResultSelected {
                mode: mode(b"markdown-content"),
                target: markdown_target(3, 0),
            },
        )],
        Some(&fixture.snapshot),
    )?;
    let [WorkspaceDialogOutcome::Selection(report)] = outcome.as_slice() else {
        return Err("Markdown result did not produce a selection report".into());
    };
    assert!(matches!(
        &report.outcome.outcome,
        DocumentSelectionOutcome::ForegroundLoadFailed(DocumentSelectionError::Host {
            requested_path,
            source: HostError::Storage(StorageError::Io { source, .. }),
        }) if requested_path == target && source.kind() == std::io::ErrorKind::InvalidData
    ));
    Ok(())
}

fn assert_failed_markdown_jump(
    fixture: &Fixture,
    existing: &std::path::Path,
    before: &crate::DocumentState,
) {
    let view = fixture.owner.view();
    assert!(matches!(
        view.active,
        ActiveDocumentView::Text { ref path, ref state }
            if path == existing && state == before
    ));
    assert_eq!(view.documents.len(), 1);
    assert!(!view.search_modal_open);
    assert_eq!(view.view_mode, WorkspaceViewMode::CodeOnly);
    assert_eq!(view.scroll_to_line, Some(1));
}
