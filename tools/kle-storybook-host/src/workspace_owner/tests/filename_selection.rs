use super::{TestResult, fixture::Fixture, snapshot::OwnerSnapshot};
use crate::{
    ActiveDocumentView, FilenameDialogLabels, FilenameDialogSession, FilenameEntry,
    FilenameWorkspace,
};
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const REVISION: u64 = 0x0102_0304_0506_0708;

fn labels() -> FilenameDialogLabels {
    FilenameDialogLabels {
        title: "File search".into(),
        mode: "Filename".into(),
        match_case: "Match case".into(),
        match_word: "Whole word".into(),
        use_regex: "Regular expression".into(),
        controls: katana_ui_core::egui::text_command_surface::KucDialogControls {
            cancel: "Cancel".into(),
            select: "Select".into(),
            search: "Search".into(),
            include: "Include".into(),
            exclude: "Exclude".into(),
            clear_history: "Clear history".into(),
            delete_history: "Delete history".into(),
            empty: "No results".into(),
        },
    }
}

fn selection(path: PathBuf) -> TestResult<crate::FilenameDialogSelection> {
    let workspace = FilenameWorkspace {
        root: path
            .parent()
            .ok_or("selection path has no parent")?
            .to_owned(),
        tree: vec![FilenameEntry::File(path)],
    };
    let mut session = FilenameDialogSession::default();
    session
        .apply_input_frame(
            &[SelectionDialogEvent {
                revision: REVISION,
                occurrence: 1,
                operation: SelectionDialogOperation::QueryChanged {
                    mode: KucDialogTarget::from_opaque_bytes(b"filename"),
                    value: "md".into(),
                },
            }],
            REVISION,
            Some(&workspace),
        )
        .map_err(|error| format!("{error:?}"))?;
    Ok(session
        .project(REVISION, &labels(), Some(&workspace))?
        .into_parts()
        .1)
}

fn event(target: KucDialogTarget) -> SelectionDialogEvent {
    SelectionDialogEvent {
        revision: REVISION,
        occurrence: 1,
        operation: SelectionDialogOperation::ResultSelected {
            mode: KucDialogTarget::from_opaque_bytes(b"filename"),
            target,
        },
    }
}

fn first_row_target() -> KucDialogTarget {
    KucDialogTarget::from_opaque_bytes(b"\x01\x02\x03\x04\x05\x06\x07\x08\0\0\0\0\0\0\0\0")
}

fn assert_opened_and_saved(fixture: &Fixture, path: &Path) -> TestResult {
    let view = fixture.owner.view();
    assert!(view.documents.iter().any(|document| document.path == path));
    assert!(
        matches!(view.active, ActiveDocumentView::Text { path: ref active, .. } if active == path)
    );
    assert!(!view.search_modal_open);
    assert!(view.settings_save_error.is_none());
    let saved = fixture.saved()?;
    assert!(
        saved["workspace"]["open_tabs"]
            .as_array()
            .is_some_and(|tabs| {
                tabs.iter()
                    .any(|saved_path| saved_path == path.to_string_lossy().as_ref())
            })
    );
    assert!(saved["behavior"]["confirm_close_dirty_tab"].as_bool() == Some(true));
    Ok(())
}

#[test]
fn existing_tab_reuse_closes_modal_without_opening_an_extra_entry() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let selection = selection(fixture.paths[0].clone())?;
    fixture.owner.set_search_modal_open(true)?.binding_epoch?;
    let before_count = fixture.owner.view().documents.len();
    let report = fixture
        .owner
        .select_filename_result(&selection, &event(first_row_target()))?
        .ok_or("existing result was not selected")?;
    report.binding_epoch?;
    assert!(matches!(
        report.outcome.outcome,
        crate::DocumentSelectionOutcome::ReusedText
    ));
    assert!(report.outcome.append_save.is_none());
    assert_eq!(fixture.owner.view().documents.len(), before_count);
    assert!(
        matches!(fixture.owner.view().active, ActiveDocumentView::Text { ref path, .. } if path == &fixture.paths[0])
    );
    assert!(!fixture.owner.view().search_modal_open);
    fixture.unchanged_hosts()
}

#[test]
fn unopened_actual_file_uses_existing_foreground_open_and_save_policy() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let path = fixture.directory.path().join("new.md");
    fs::write(&path, b"new document\n")?;
    let selection = selection(path.clone())?;
    fixture.owner.set_search_modal_open(true)?.binding_epoch?;
    let report = fixture
        .owner
        .select_filename_result(&selection, &event(first_row_target()))?
        .ok_or("existing result was not selected")?;
    report.binding_epoch?;
    assert!(matches!(
        report.outcome.outcome,
        crate::DocumentSelectionOutcome::OpenedText
    ));
    assert!(report.outcome.append_save.is_some());
    assert_opened_and_saved(&fixture, &path)?;
    assert_eq!(fs::read(path)?, b"new document\n");
    Ok(())
}

#[test]
fn disappeared_result_returns_none_without_changing_owner_or_disk() -> TestResult {
    let mut fixture = Fixture::new(Some(0), false)?;
    let path = fixture.paths[3].clone();
    let selection = selection(path.clone())?;
    fs::remove_file(&path)?;
    let before = OwnerSnapshot::capture(&fixture)?;
    assert!(
        fixture
            .owner
            .select_filename_result(&selection, &event(first_row_target()))?
            .is_none()
    );
    before.unchanged(&fixture)
}

mod invalid_events;
mod outcomes;
