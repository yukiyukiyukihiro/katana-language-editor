use super::super::{WorkspaceDialogOutcome, WorkspaceSearchDialog};
use super::fixture::{Fixture, event, filename_target, labels, markdown_target, mode, query};
use crate::{ActiveDocumentView, WorkspaceSearchEntry};
use katana_ui_core::egui::text_command_surface::SelectionDialogOperation;

#[path = "selection/load_failure.rs"]
mod load_failure;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn selecting_filename_result_foregrounds_and_saves_document() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[query(1, b"filename", "source")],
        Some(&fixture.snapshot),
    )?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    let outcome = dialog.apply_frame(
        &mut fixture.owner,
        &[event(
            2,
            SelectionDialogOperation::ResultSelected {
                mode: mode(b"filename"),
                target: filename_target(2, 0),
            },
        )],
        Some(&fixture.snapshot),
    )?;
    assert_selection(&outcome);
    let view = fixture.owner.view();
    assert!(
        matches!(view.active, ActiveDocumentView::Text { ref path, .. } if path.ends_with("source.md"))
    );
    assert!(!view.search_modal_open);
    assert!(fixture.saved_open_tabs()?);
    Ok(())
}

#[test]
fn selecting_markdown_result_uses_raw_path_and_jumps_to_line() -> TestResult {
    let mut fixture = Fixture::new()?;
    let path = raw_markdown_path(&mut fixture)?;
    let mut dialog = WorkspaceSearchDialog::default();
    prepare_markdown_search(&mut fixture, &mut dialog)?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    let result = dialog.apply_frame(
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
    assert_selection(&result);
    let view = fixture.owner.view();
    assert!(
        matches!(view.active, ActiveDocumentView::Text { path: ref active, .. } if active == &path)
    );
    assert_eq!(view.scroll_to_line, Some(1));
    Ok(())
}

#[test]
fn mode_change_and_markdown_result_selection_are_valid_in_one_frame() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    prepare_markdown_search(&mut fixture, &mut dialog)?;
    hide_filename_mode(&mut fixture, &mut dialog)?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    select_markdown_while_switching(&mut fixture, &mut dialog)?;
    Ok(())
}

fn select_markdown_while_switching(
    fixture: &mut Fixture,
    dialog: &mut WorkspaceSearchDialog,
) -> TestResult {
    let result = dialog.apply_frame(
        &mut fixture.owner,
        &[
            event(
                4,
                SelectionDialogOperation::ModeChanged {
                    mode: mode(b"markdown-content"),
                },
            ),
            event(
                4,
                SelectionDialogOperation::ResultSelected {
                    mode: mode(b"markdown-content"),
                    target: markdown_target(4, 0),
                },
            ),
        ],
        Some(&fixture.snapshot),
    )?;
    assert!(matches!(
        result.as_slice(),
        [_, WorkspaceDialogOutcome::Selection(_)]
    ));
    assert_eq!(fixture.owner.view().scroll_to_line, Some(1));
    Ok(())
}

fn raw_markdown_path(fixture: &mut Fixture) -> TestResult<std::path::PathBuf> {
    let path = fixture.snapshot.root.join("raw name.md");
    std::fs::rename(fixture.snapshot.root.join("source.md"), &path)?;
    fixture.snapshot.tree = vec![WorkspaceSearchEntry::File(path.clone())];
    std::fs::write(&path, "first\nneedle\nlast\n")?;
    Ok(path)
}

fn prepare_markdown_search(
    fixture: &mut Fixture,
    dialog: &mut WorkspaceSearchDialog,
) -> TestResult {
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[event(
            1,
            SelectionDialogOperation::ModeChanged {
                mode: mode(b"markdown-content"),
            },
        )],
        Some(&fixture.snapshot),
    )?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[query(2, b"markdown-content", "needle")],
        Some(&fixture.snapshot),
    )?;
    Ok(())
}

fn hide_filename_mode(fixture: &mut Fixture, dialog: &mut WorkspaceSearchDialog) -> TestResult {
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[event(
            3,
            SelectionDialogOperation::ModeChanged {
                mode: mode(b"filename"),
            },
        )],
        Some(&fixture.snapshot),
    )?;
    Ok(())
}

fn assert_selection(outcome: &[WorkspaceDialogOutcome]) {
    assert!(matches!(outcome, [WorkspaceDialogOutcome::Selection(_)]));
}

#[test]
fn missing_filename_result_does_not_select_a_document() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[query(1, b"filename", "source")],
        Some(&fixture.snapshot),
    )?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    std::fs::remove_file(fixture.snapshot.root.join("source.md"))?;
    let outcome = dialog.apply_frame(
        &mut fixture.owner,
        &[event(
            2,
            SelectionDialogOperation::ResultSelected {
                mode: mode(b"filename"),
                target: filename_target(2, 0),
            },
        )],
        Some(&fixture.snapshot),
    )?;
    assert!(matches!(
        outcome.as_slice(),
        [WorkspaceDialogOutcome::MissingFilename]
    ));
    assert!(fixture.owner.view().documents.is_empty());
    Ok(())
}
