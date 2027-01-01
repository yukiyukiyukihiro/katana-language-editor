use super::{CaseFixture, ExpectedDocument as Doc, FunctionalRunState, ORIGINAL, TestResult};
use crate::functional_input::InputFailure;
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass as Class;
use std::{fs, rc::Rc};
mod records;

#[test]
fn actual_bold_undo_redo_capture_every_click_frame_and_settled_owner() -> TestResult {
    let mut fixture = selected()?;
    let output = tempfile::tempdir()?;
    for (identity, class, expected) in [
        ("bold", Class::FloatingToolbar, Doc::BOLDED),
        ("undo", Class::Toolbar, Doc::UNDO_BOLD),
        ("redo", Class::Toolbar, Doc::REDO_BOLD),
    ] {
        let path = output.path().join(identity);
        let stages = records::capture(&mut fixture.host, &path, identity, class)?;
        fixture
            .host
            .expect_document(identity, &fixture.root, expected)?;
        fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
        records::settle(&mut fixture.host, &path)?;
        fixture
            .host
            .expect_document(identity, &fixture.root, expected)?;
        fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
        records::verify(&path, &stages)?;
        fixture.assert_owner()?;
    }
    Ok(())
}

#[test]
fn actual_writer_failure_aborts_click_before_effect_without_swallowing_error() -> TestResult {
    let mut fixture = selected()?;
    let output = tempfile::tempdir()?;
    let blocked = output.path().join("blocked");
    fs::write(&blocked, "retained file")?;
    let mut observations = 0;
    let result =
        fixture
            .host
            .input_click_observed("bold", Class::FloatingToolbar, |host, frame| {
                observations += 1;
                frame
                    .write_artifact(host, &blocked, "input")
                    .map_err(InputFailure::Artifact)?;
                Ok(())
            });
    let error = result.err().ok_or("writer failure was swallowed")?;
    assert!(matches!(&error, InputFailure::Artifact(_)));
    assert!(std::error::Error::source(&error).is_some());
    assert_eq!(observations, 1);
    fixture
        .host
        .expect_document("aborted click", &fixture.root, Doc::SELECTED)?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    assert_eq!(fs::read_to_string(blocked)?, "retained file");
    fixture.assert_owner()
}

#[test]
fn observer_discard_cannot_resume_click_from_a_stale_frame() -> TestResult {
    let mut fixture = selected()?;
    let context = fixture.host.functional_context()?;
    let mut observations = 0;
    let result = fixture
        .host
        .input_click_observed("bold", Class::FloatingToolbar, |_, _| {
            observations += 1;
            context.request_discard("recording callback invalidation regression");
            Ok(())
        });
    assert!(matches!(result, Err(InputFailure::MultipleRootPasses)));
    assert_eq!(observations, 1);
    fixture
        .host
        .expect_document("observer discard", &fixture.root, Doc::SELECTED)?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()
}

#[test]
fn observer_document_switch_cannot_apply_the_pending_click_to_another_document() -> TestResult {
    let mut fixture = selected()?;
    let owner = Rc::clone(&fixture.host.workspace.as_ref().ok_or("workspace")?.owner);
    let second = fixture.root.join("second.md");
    let mut selection = None;
    let result = fixture
        .host
        .input_click_observed("bold", Class::FloatingToolbar, |_, _| {
            selection = Some(owner.try_borrow_mut().map(|mut owner| {
                owner.select_document(&second, kle_storybook_host::SelectionIntent::Foreground)
            }));
            Ok(())
        });
    selection
        .ok_or("document switch callback missing")???
        .binding_epoch?;
    assert!(matches!(result, Err(InputFailure::Observation(_))));
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    assert_eq!(
        fs::read_to_string(second)?,
        crate::functional_cases::SECONDARY
    );
    fixture.assert_owner()
}

fn selected() -> Result<CaseFixture, Box<dyn std::error::Error>> {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_focus_text()?;
    fixture
        .host
        .input_events(FunctionalRunState::select_all())?;
    fixture
        .host
        .expect_document("media select all", &fixture.root, Doc::SELECTED)?;
    Ok(fixture)
}
