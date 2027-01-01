use super::*;
use fixture::{REVISION, event, labels, session, workspace};
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};

#[cfg(unix)]
mod filesystem;
mod fixture;
mod navigation;
type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn empty_result_notice_follows_the_original_raw_query_condition() -> TestResult {
    for (query, searched) in [("", false), (" ", true), ("no-match", true)] {
        let mut session = FilenameDialogSession::default();
        session.apply_input_frame(&empty_notice_input(query), REVISION, None)?;
        assert_eq!(
            session.project_mode(&labels(), Vec::new()).searched,
            searched
        );
    }
    Ok(())
}

fn empty_notice_input(query: &str) -> [SelectionDialogEvent; 2] {
    [
        SelectionDialogEvent {
            revision: REVISION,
            occurrence: 1,
            operation: SelectionDialogOperation::QueryChanged {
                mode: crate::FilenameDialogSession::mode_target(),
                value: query.into(),
            },
        },
        SelectionDialogEvent {
            revision: REVISION,
            occurrence: 2,
            operation: SelectionDialogOperation::IncludeChanged {
                mode: crate::FilenameDialogSession::mode_target(),
                value: "no-match".into(),
            },
        },
    ]
}

#[test]
fn generated_search_lease_joins_the_real_retained_root_without_document_effects() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let session = session(&workspace)?;
    let (lease, selection) = session
        .project(REVISION, &labels(), Some(&workspace))?
        .into_parts();
    let host = crate::FunctionalEditorHost::new()?;
    let before = host.state();
    let mut editor = crate::LeaseProvider::new(host.clone())
        .editor()
        .map_err(|error| format!("{error:?}"))?;
    assert!(editor.synchronize_selection_dialog(lease)?);
    assert_eq!(selection.targets.len(), 3);
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn rows_preserve_order_duplicate_paths_and_native_relative_labels() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let session = session(&workspace)?;
    let (rows, selection) = rows::project(session.search().results(), REVISION, Some(&workspace))?;
    assert_eq!(
        rows.iter()
            .map(|row| row.label.as_str())
            .collect::<Vec<_>>(),
        ["日本語⭐️.md", "日本語⭐️.md", "other.md"]
    );
    assert_ne!(rows[0].target, rows[1].target);
    assert_eq!(selection.targets[0].1, selection.targets[1].1);
    assert_eq!(selection.targets[2].1, directory.path().join("other.md"));
    Ok(())
}

#[test]
fn selecting_a_known_existing_path_returns_the_original_raw_path() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let path = directory.path().join("日本語⭐️.md");
    std::fs::write(&path, b"document")?;
    let (_, selection) = session(&workspace)?
        .project(REVISION, &labels(), Some(&workspace))?
        .into_parts();
    let selected = event(selection.targets[1].0.clone());
    assert_eq!(selection.resolve_selection(&selected)?, Some(path.clone()));
    assert_eq!(std::fs::read(&path)?, b"document");
    std::fs::remove_file(&path)?;
    assert_eq!(selection.resolve_selection(&selected)?, None);
    Ok(())
}

#[test]
fn selection_rejects_a_stale_revision_before_resolving_the_target() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let (_, selection) = session(&workspace)?
        .project(REVISION, &labels(), Some(&workspace))?
        .into_parts();
    let mut stale = event(selection.targets[0].0.clone());
    stale.revision = REVISION - 1;
    assert_eq!(
        selection.resolve_selection(&stale),
        Err(FilenameDialogProjectionError::StaleRevision {
            expected: REVISION,
            received: REVISION - 1
        })
    );
    Ok(())
}

#[test]
fn selection_rejects_a_wrong_mode_with_an_otherwise_known_target() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let (_, selection) = session(&workspace)?
        .project(REVISION, &labels(), Some(&workspace))?
        .into_parts();
    let wrong = SelectionDialogEvent {
        revision: REVISION,
        occurrence: 1,
        operation: SelectionDialogOperation::ResultSelected {
            mode: KucDialogTarget::from_opaque_bytes(b"unknown"),
            target: selection.targets[0].0.clone(),
        },
    };
    assert_eq!(
        selection.resolve_selection(&wrong),
        Err(FilenameDialogProjectionError::UnknownMode)
    );
    Ok(())
}

#[test]
fn selection_rejects_unknown_targets_and_non_selection_operations() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let (_, selection) = session(&workspace)?
        .project(REVISION, &labels(), Some(&workspace))?
        .into_parts();
    let unknown = KucDialogTarget::from_opaque_bytes(b"unknown");
    assert_eq!(
        selection.resolve_selection(&event(unknown)),
        Err(FilenameDialogProjectionError::UnknownTarget)
    );
    let cancelled = SelectionDialogEvent {
        operation: SelectionDialogOperation::Cancelled,
        ..event(selection.targets[0].0.clone())
    };
    assert_eq!(
        selection.resolve_selection(&cancelled),
        Err(FilenameDialogProjectionError::UnsupportedOperation)
    );
    Ok(())
}

#[test]
fn a_new_projection_rejects_a_previous_generations_target() -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = workspace(directory.path());
    let session = session(&workspace)?;
    let (_, previous) = session
        .project(REVISION, &labels(), Some(&workspace))?
        .into_parts();
    let (_, current) = session
        .project(REVISION + 1, &labels(), Some(&workspace))?
        .into_parts();
    assert_ne!(previous.targets[0].0, current.targets[0].0);
    let mut outdated = event(previous.targets[0].0.clone());
    outdated.revision = REVISION + 1;
    assert_eq!(
        current.resolve_selection(&outdated),
        Err(FilenameDialogProjectionError::UnknownTarget)
    );
    Ok(())
}
