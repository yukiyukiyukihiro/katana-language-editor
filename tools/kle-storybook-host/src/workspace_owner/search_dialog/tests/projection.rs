use super::super::{WorkspaceDialogError, WorkspaceDialogLabels, WorkspaceSearchDialog};
use super::fixture::{Fixture, TestResult, event, filename_target, labels, mode, query};
use katana_ui_core::egui::text_command_surface::SelectionDialogOperation;

#[test]
fn search_presentation_english_defaults_match_katana() {
    let labels = WorkspaceDialogLabels::english();
    assert_eq!(labels.filename_query_hint, "Search by filename…");
    assert_eq!(labels.filename_include_hint, "Include (comma-separated)");
    assert_eq!(labels.filename_exclude_hint, "Exclude (comma-separated)");
    assert_eq!(labels.markdown_query_hint, "Search Markdown content…");
    assert_eq!(labels.markdown_history_heading, "Recent Searches");
}

#[test]
fn search_mode_presentation_is_accepted_by_the_real_kuc_root() -> TestResult {
    let mut fixture = Fixture::new()?;
    let labels = WorkspaceDialogLabels::english();
    let mut dialog = WorkspaceSearchDialog::default();
    let lease = dialog.project(&labels, Some(&fixture.snapshot), true)?;
    let host = crate::FunctionalEditorHost::new()?;
    let mut editor = crate::LeaseProvider::new(host)
        .editor()
        .map_err(|error| format!("{error:?}"))?;
    assert!(editor.synchronize_selection_dialog(lease)?);

    dialog.apply_frame(
        &mut fixture.owner,
        &[event(
            1,
            SelectionDialogOperation::IncludeChanged {
                mode: mode(b"filename"),
                value: "[".into(),
            },
        )],
        Some(&fixture.snapshot),
    )?;
    let invalid_lease = dialog.project(&labels, Some(&fixture.snapshot), true)?;
    let plan = dialog.filename.search().plan();
    assert!(!plan.include_issues().is_empty());
    assert!(plan.exclude_issues().is_empty());
    assert!(editor.synchronize_selection_dialog(invalid_lease)?);
    Ok(())
}

#[test]
fn unchanged_projection_retains_the_displayed_generation_and_result_mapping() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    assert!(changed(&mut dialog, &fixture, &labels(), true)?);
    for _ in 0..3 {
        assert!(!changed(&mut dialog, &fixture, &labels(), true)?);
        assert_eq!(dialog.revision, 1);
    }
    type_query(&mut dialog, &mut fixture, 1, "source")?;
    assert!(changed(&mut dialog, &fixture, &labels(), true)?);
    assert!(!changed(&mut dialog, &fixture, &labels(), true)?);
    assert_eq!(dialog.revision, 2);
    let selected = event(
        2,
        SelectionDialogOperation::ResultSelected {
            mode: mode(b"filename"),
            target: filename_target(2, 0),
        },
    );
    let outcome = dialog.apply_frame(&mut fixture.owner, &[selected], Some(&fixture.snapshot))?;
    assert!(matches!(
        outcome.as_slice(),
        [super::super::WorkspaceDialogOutcome::Selection(_)]
    ));
    Ok(())
}

#[test]
fn changed_projection_rejects_old_notifications_before_mutating_input() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    changed(&mut dialog, &fixture, &labels(), true)?;
    type_query(&mut dialog, &mut fixture, 1, "source")?;
    changed(&mut dialog, &fixture, &labels(), true)?;
    assert!(matches!(
        dialog.apply_frame(
            &mut fixture.owner,
            &[query(1, b"filename", "wrong")],
            Some(&fixture.snapshot)
        ),
        Err(WorkspaceDialogError::StaleRevision)
    ));
    assert_eq!(dialog.filename.query(), "source");
    Ok(())
}

#[test]
fn labels_open_state_and_explicit_workspace_clear_require_new_leases() -> TestResult {
    let fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    changed(&mut dialog, &fixture, &labels(), false)?;
    assert!(!changed(&mut dialog, &fixture, &labels(), false)?);
    assert!(changed(&mut dialog, &fixture, &labels(), true)?);
    let mut translated = labels();
    translated.filename.match_case = "translated label".into();
    assert!(changed(&mut dialog, &fixture, &translated, true)?);
    translated.filename_query_hint = "translated hint".into();
    assert!(changed(&mut dialog, &fixture, &translated, true)?);
    assert!(!changed(&mut dialog, &fixture, &translated, true)?);
    dialog.clear_workspace_results();
    assert!(changed(&mut dialog, &fixture, &translated, true)?);
    Ok(())
}

fn changed(
    dialog: &mut WorkspaceSearchDialog,
    fixture: &Fixture,
    labels: &WorkspaceDialogLabels,
    open: bool,
) -> TestResult<bool> {
    Ok(dialog
        .project_if_changed(labels, Some(&fixture.snapshot), open)?
        .is_some())
}

fn type_query(
    dialog: &mut WorkspaceSearchDialog,
    fixture: &mut Fixture,
    revision: u64,
    value: &str,
) -> TestResult {
    dialog.apply_frame(
        &mut fixture.owner,
        &[query(revision, b"filename", value)],
        Some(&fixture.snapshot),
    )?;
    Ok(())
}
