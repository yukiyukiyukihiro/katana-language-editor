use super::super::WorkspaceSearchDialog;
use super::fixture::{Fixture, event, labels, mode, query};
use katana_ui_core::egui::text_command_surface::SelectionDialogOperation;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn applies_queries_to_independent_modes() -> TestResult {
    let mut fixture = Fixture::new()?;
    let mut dialog = WorkspaceSearchDialog::default();
    apply_query(&mut fixture, &mut dialog, 1, b"filename", "source")?;
    assert_eq!(dialog.filename.query(), "source");
    assert_eq!(dialog.markdown.query(), "");
    apply_mode(&mut fixture, &mut dialog, 2, b"markdown-content")?;
    apply_query(&mut fixture, &mut dialog, 3, b"markdown-content", "needle")?;
    assert_eq!(dialog.filename.query(), "source");
    assert_eq!(dialog.markdown.query(), "needle");
    Ok(())
}

fn apply_query(
    fixture: &mut Fixture,
    dialog: &mut WorkspaceSearchDialog,
    revision: u64,
    selected_mode: &[u8],
    value: &str,
) -> TestResult {
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[query(revision, selected_mode, value)],
        Some(&fixture.snapshot),
    )?;
    Ok(())
}

fn apply_mode(
    fixture: &mut Fixture,
    dialog: &mut WorkspaceSearchDialog,
    revision: u64,
    selected_mode: &[u8],
) -> TestResult {
    dialog.project(&labels(), Some(&fixture.snapshot), true)?;
    dialog.apply_frame(
        &mut fixture.owner,
        &[event(
            revision,
            SelectionDialogOperation::ModeChanged {
                mode: mode(selected_mode),
            },
        )],
        Some(&fixture.snapshot),
    )?;
    Ok(())
}
