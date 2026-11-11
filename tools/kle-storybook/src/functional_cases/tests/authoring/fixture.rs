use super::super::{CaseFixture, TestResult};
use crate::functional_cases::{ExpectedDocument as Doc, ORIGINAL};
use crate::functional_run::FunctionalRunState;
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass as Class;

const AUTHORING_EDIT_REVISION: u64 = 2;
const AUTHORING_REDO_REVISION: u64 = 4;

pub(super) enum Route {
    Floating,
    Code,
    Context,
}

pub(super) fn check(
    route: Route,
    identity: &'static str,
    text: &'static str,
    selection: (usize, usize),
) -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_focus_text()?;
    fixture
        .host
        .input_events(FunctionalRunState::select_all())?;
    expect(&fixture, identity, Doc::SELECTED)?;
    activate(&mut fixture, route, identity)?;
    expect(
        &fixture,
        identity,
        Doc::new(text, selection, AUTHORING_EDIT_REVISION, (1, 0), true),
    )?;
    fixture.host.input_toolbar("undo")?;
    expect(&fixture, identity, Doc::UNDO_BOLD)?;
    fixture.host.input_toolbar("redo")?;
    expect(
        &fixture,
        identity,
        Doc::new(text, selection, AUTHORING_REDO_REVISION, (1, 0), true),
    )
}

fn activate(fixture: &mut CaseFixture, route: Route, identity: &'static str) -> TestResult {
    match route {
        Route::Floating => fixture.host.input_click(identity, Class::FloatingToolbar)?,
        Route::Code => {
            fixture
                .host
                .input_click("code_block", Class::DropdownTrigger)?;
            expect(fixture, identity, Doc::SELECTED)?;
            fixture.host.input_click(identity, Class::DropdownItem)?;
        }
        Route::Context => {
            fixture.host.input_context_open()?;
            expect(fixture, identity, Doc::SELECTED)?;
            fixture.host.input_click("edit", Class::ContextMenuItem)?;
            expect(fixture, identity, Doc::SELECTED)?;
            fixture.host.input_click(identity, Class::ContextMenuItem)?;
        }
    }
    Ok(())
}

fn expect(fixture: &CaseFixture, identity: &'static str, expected: Doc) -> TestResult {
    fixture
        .host
        .expect_document(identity, &fixture.root, expected)?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()
}
