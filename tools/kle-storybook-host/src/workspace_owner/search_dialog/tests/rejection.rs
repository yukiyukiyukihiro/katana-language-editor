use super::super::WorkspaceSearchDialog;
use super::fixture::{Fixture, event, filename_target, labels, markdown_target, mode, query};
use katana_ui_core::egui::text_command_surface::SelectionDialogOperation;
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
type DiskSnapshot = Vec<(PathBuf, Vec<u8>)>;

fn disk_snapshot(root: &Path) -> TestResult<DiskSnapshot> {
    let mut files = fs::read_dir(root)?
        .map(|entry| {
            let path = entry?.path();
            Ok((path.clone(), fs::read(path)?))
        })
        .collect::<Result<Vec<_>, std::io::Error>>()?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(files)
}

#[test]
fn rejects_invalid_and_stale_event_batches_without_partial_input() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    let events = [
        query(1, b"filename", "changed"),
        query(1, b"unknown", "bad"),
    ];
    assert!(
        dialog
            .apply_frame(&mut fixture.owner, &events, Some(&fixture.snapshot))
            .is_err()
    );
    assert_eq!(dialog.filename.query(), "");
    assert!(
        dialog
            .apply_frame(
                &mut fixture.owner,
                &[query(2, b"filename", "stale")],
                Some(&fixture.snapshot)
            )
            .is_err()
    );
    assert_eq!(dialog.filename.query(), "");
    Ok(())
}

#[test]
fn rejects_nonterminal_notification_after_filename_selection() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[query(1, b"filename", "source")],
        Some(&fixture.snapshot),
    )?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    let events = [
        event(
            2,
            SelectionDialogOperation::ResultSelected {
                mode: mode(b"filename"),
                target: filename_target(2, 0),
            },
        ),
        query(2, b"filename", "late notification"),
    ];
    assert!(
        dialog
            .apply_frame(&mut fixture.owner, &events, Some(&fixture.snapshot))
            .is_err()
    );
    assert_eq!(dialog.filename.query(), "source");
    assert!(fixture.owner.view().documents.is_empty());
    Ok(())
}

#[test]
fn rejects_hidden_markdown_result_without_owner_or_disk_changes() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    prepare_hidden_markdown_result(&mut fixture, &mut dialog)?;
    let disk_before = disk_snapshot(&fixture.snapshot.root)?;
    let owner_before = owner_snapshot(&fixture);
    reject_hidden_result(&mut fixture, &mut dialog)?;
    assert_eq!(owner_snapshot(&fixture), owner_before);
    assert_eq!(disk_snapshot(&fixture.snapshot.root)?, disk_before);
    Ok(())
}

fn prepare_hidden_markdown_result(
    fixture: &mut Fixture,
    dialog: &mut WorkspaceSearchDialog,
) -> TestResult {
    enter_markdown_mode(fixture, dialog)?;
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[query(2, b"markdown-content", "needle")],
        Some(&fixture.snapshot),
    )?;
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

fn enter_markdown_mode(fixture: &mut Fixture, dialog: &mut WorkspaceSearchDialog) -> TestResult {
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
    Ok(())
}

fn owner_snapshot(fixture: &Fixture) -> (String, usize, bool, Option<usize>) {
    let view = fixture.owner.view();
    (
        format!("{:?}", view.active),
        view.documents.len(),
        view.search_modal_open,
        view.scroll_to_line,
    )
}

fn reject_hidden_result(fixture: &mut Fixture, dialog: &mut WorkspaceSearchDialog) -> TestResult {
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    let hidden_result = event(
        4,
        SelectionDialogOperation::ResultSelected {
            mode: mode(b"markdown-content"),
            target: markdown_target(4, 0),
        },
    );
    assert!(
        dialog
            .apply_frame(
                &mut fixture.owner,
                &[hidden_result],
                Some(&fixture.snapshot),
            )
            .is_err()
    );
    Ok(())
}
