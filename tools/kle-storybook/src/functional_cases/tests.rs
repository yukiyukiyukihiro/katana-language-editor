use super::{ExpectedDocument, FunctionalCase, ORIGINAL};
use crate::functional_run::FunctionalRunState;

mod authoring;
mod click_media;
mod continuations;
mod failures;
mod fixture;
mod format_context;
mod keyboard_search;
mod multipass;
mod save_io;
mod typing;
use fixture::CaseFixture;
type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn real_fs_bold_undo_redo_preserve_owner_selection_revision_and_disk() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::BoldHistory, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn real_query_navigation_preserves_document_and_uses_expected_matches() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::SearchNavigation, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn real_empty_replace_current_and_history_have_independent_expected_text() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::ReplaceCurrentEmpty, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn real_empty_replace_all_and_history_have_independent_expected_text() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::ReplaceAllEmpty, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn real_context_save_and_later_undo_redo_do_not_rewrite_disk() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::SaveHistory, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn nonempty_replacement_uses_public_accesskit_focus_and_real_text() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::NonemptyAx, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn nonempty_replacement_tab_probe_must_establish_actual_replacement_focus() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::NonemptyTab, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn regex_capture_replacement_uses_actual_accesskit_focused_input() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::RegexAx, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn regex_capture_replacement_tab_probe_has_no_focus_fallback() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture
        .host
        .run_functional_case(FunctionalCase::RegexTab, &fixture.root)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn actual_typing_requires_real_kuc_final_selection_notification() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_focus_text()?;
    fixture
        .host
        .input_events(FunctionalRunState::select_all())?;
    fixture
        .host
        .expect_document("before typing", &fixture.root, ExpectedDocument::SELECTED)?;
    fixture
        .host
        .input_events(vec![egui::Event::Text("入力".into())])?;
    fixture
        .host
        .expect_document("real typing", &fixture.root, ExpectedDocument::TYPED)?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()?;
    Ok(())
}
