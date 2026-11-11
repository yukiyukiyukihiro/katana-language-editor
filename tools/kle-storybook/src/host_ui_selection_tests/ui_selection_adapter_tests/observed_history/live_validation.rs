use super::*;
use fixture::Fixture;
use katana_language_editor::editing::EditingError;
const REJECTED_DOCUMENT_COUNT: usize = 3;

#[test]
fn component_rejects_stale_readonly_and_foreign_live_values_without_losing_the_real_plan()
-> TestResult {
    let mut fixture = Fixture::new()?;
    let last = fixture.step(RAPID, vec![egui::Event::Text("a".into())])?;
    let expected = fixture
        .history
        .plan_undo(&last.after_document, fixture.binding)?;
    let ui = last.after.snapshot().cloned().ok_or("actual UI missing")?;
    for (invalid, error) in rejected_documents(&last.after_document)? {
        assert_eq!(
            fixture
                .history
                .observe_before(RAPID, &invalid, fixture.binding, ui.clone()),
            Err(HistoryTransitionError::Editing(error))
        );
        let after = fixture
            .history
            .plan_undo(&last.after_document, fixture.binding)?;
        assert_eq!(after.result(), expected.result());
        assert_eq!(after.ui_restore(), expected.ui_restore());
    }
    Ok(())
}

fn rejected_documents(
    live: &DocumentSnapshot,
) -> Result<[(DocumentSnapshot, EditingError); REJECTED_DOCUMENT_COUNT], EditingError> {
    let revision = live.revision();
    Ok([
        (
            document(live, live.text(), revision + 1, false)?,
            EditingError::StaleRevision {
                expected: revision,
                actual: revision + 1,
            },
        ),
        (
            document(live, live.text(), revision, true)?,
            EditingError::ReadOnly,
        ),
        (
            document(live, "foreign", revision, false)?,
            EditingError::PreimageMismatch,
        ),
    ])
}

fn document(
    live: &DocumentSnapshot,
    text: &str,
    revision: u64,
    read_only: bool,
) -> Result<DocumentSnapshot, EditingError> {
    DocumentSnapshot::new(text, live.selection(), revision, read_only)
}
