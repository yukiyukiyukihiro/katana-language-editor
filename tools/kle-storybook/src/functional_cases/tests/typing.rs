use super::{CaseFixture, TestResult};
use crate::functional_cases::{ExpectedDocument, ORIGINAL};
use crate::functional_run::FunctionalRunState;

#[test]
fn ime_preedit_does_not_commit_and_commit_requires_real_final_selection() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_focus_text()?;
    fixture
        .host
        .input_events(FunctionalRunState::select_all())?;
    fixture
        .host
        .input_events(vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "入力".into(),
            active_range_chars: None,
        })])?;
    fixture.host.expect_document(
        "preedit is not a commit",
        &fixture.root,
        ExpectedDocument::SELECTED,
    )?;
    fixture
        .host
        .input_events(vec![egui::Event::Ime(egui::ImeEvent::Commit(
            "入力".into(),
        ))])?;
    fixture
        .host
        .expect_document("IME actual commit", &fixture.root, ExpectedDocument::TYPED)?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()?;
    Ok(())
}
