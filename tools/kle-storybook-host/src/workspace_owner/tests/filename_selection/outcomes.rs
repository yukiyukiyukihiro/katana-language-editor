use super::super::filename_selection::{
    assert_opened_and_saved, event, first_row_target, selection,
};
use super::super::{TestResult, fixture::Fixture};
use crate::{ActiveDocumentView, DocumentSelectionOutcome};
use std::{fs, path::Path};

#[test]
fn opened_document_reports_outcome_and_read_only_policy() -> TestResult {
    for read_only in [false, true] {
        let mut fixture = Fixture::new(Some(0), false)?;
        fixture.owner.context.policy.read_only = read_only;
        let path = fixture.directory.path().join("new.md");
        fs::write(&path, b"new document\n")?;
        let selection = selection(path.clone())?;
        let report = fixture
            .owner
            .select_filename_result(&selection, &event(first_row_target()))?
            .ok_or("new result was not selected")?;
        report.binding_epoch?;
        assert!(matches!(
            report.outcome.outcome,
            DocumentSelectionOutcome::OpenedText
        ));
        let saved = report.outcome.append_save.as_ref();
        assert!(saved.is_some_and(Result::is_ok));
        assert_new_text_state(&fixture, &path, read_only)?;
        assert_opened_and_saved(&fixture, &path)?;
    }
    Ok(())
}

fn assert_new_text_state(fixture: &Fixture, path: &Path, read_only: bool) -> TestResult {
    match fixture.owner.view().active {
        ActiveDocumentView::Text {
            path: active,
            state,
        } => {
            assert_eq!(active.as_path(), path);
            assert_eq!(state.read_only, read_only);
            assert_eq!(state.text, "new document\n");
            assert!(!state.dirty);
        }
        active => return Err(format!("expected text document, got {active:?}").into()),
    }
    Ok(())
}
