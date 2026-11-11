use std::collections::HashSet;

use katana_language_editor::{
    editing::{ByteSelection, DocumentSnapshot},
    markdown::{MarkdownEditor, MarkdownOperation},
};
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass as Class;

use super::{
    authoring_fixtures::{AuthoringCase, AuthoringRoute, CASES, TEXT},
    document::assert_document,
    selection::select_all,
    support::Session,
};

#[test]
fn actual_kuc_authoring_routes_match_thirty_operations() -> Result<(), String> {
    run_matrix("floating/context/code routes", run_case)
}

pub(super) fn run_matrix(
    matrix: &str,
    run: impl Fn(&AuthoringCase) -> Result<(), String>,
) -> Result<(), String> {
    check_fixture_coverage()?;
    let mut failures = Vec::new();
    let mut attempted = 0;
    for case in &CASES {
        attempted += 1;
        if let Err(error) = run(case) {
            failures.push(format!("{}: {error}", case.id));
        }
    }
    if attempted != 30 || !failures.is_empty() {
        return Err(format!(
            "{matrix}: attempted={attempted}/30, failures={failures:#?}"
        ));
    }
    Ok(())
}

fn check_fixture_coverage() -> Result<(), String> {
    let counts = [
        AuthoringRoute::Floating,
        AuthoringRoute::ContextMenu,
        AuthoringRoute::CodeDropdown,
    ]
    .map(|route| CASES.iter().filter(|case| case.route == route).count());
    let ids: HashSet<_> = CASES.iter().map(|case| case.id).collect();
    if CASES.len() != 30 || counts != [10, 3, 17] || ids.len() != 30 {
        return Err(format!(
            "authoring fixture coverage differs: total={}, counts(floating,context,code)={counts:?}, unique={}",
            CASES.len(),
            ids.len()
        ));
    }
    Ok(())
}

fn run_case(case: &AuthoringCase) -> Result<(), String> {
    let expected = expected_snapshot(case.operation)?;
    let mut session = Session::new(TEXT, false)?;
    select_all(&mut session)?;
    assert_document(&session, TEXT, (0, 15), 1, (0, 0), false)?;
    activate(&mut session, case).map_err(|error| {
        format!(
            "{error}; actual click trace={:?}",
            session.last_click_trace()
        )
    })?;
    assert_expected(&mut session, &expected)
}

pub(super) fn expected_snapshot(operation: MarkdownOperation) -> Result<DocumentSnapshot, String> {
    let original = DocumentSnapshot::new(TEXT, ByteSelection::new(0, 15), 1, false)
        .map_err(|error| error.to_string())?;
    let transaction =
        MarkdownEditor::transform(&original, operation).map_err(|error| error.to_string())?;
    let expected = transaction
        .apply(&original)
        .map_err(|error| error.to_string())?;
    if expected.text() == TEXT || expected.revision() != 2 {
        return Err(format!(
            "fixture did not produce a meaningful expected edit: {operation:?}"
        ));
    }
    Ok(expected)
}

fn activate(session: &mut Session, case: &AuthoringCase) -> Result<(), String> {
    match case.route {
        AuthoringRoute::Floating => session.click(case.id, Class::FloatingToolbar),
        AuthoringRoute::ContextMenu => super::context_route::activate(session, case),
        AuthoringRoute::CodeDropdown => {
            open_code_dropdown(session)?;
            session.click(case.id, Class::DropdownItem)
        }
    }
}

fn open_code_dropdown(session: &mut Session) -> Result<(), String> {
    let before = session.state();
    session.click("code_block", Class::DropdownTrigger)?;
    if session.state() != before {
        return Err(format!(
            "opening code dropdown changed document state: before={before:?}, after={:?}",
            session.state()
        ));
    }
    session.assert_accesskit_text(TEXT)
}

pub(super) fn assert_expected(
    session: &mut Session,
    expected: &DocumentSnapshot,
) -> Result<(), String> {
    let selection = expected.selection();
    assert_document(
        session,
        expected.text(),
        (selection.anchor(), selection.focus()),
        expected.revision(),
        (1, 0),
        true,
    )?;
    session.assert_accesskit_text(expected.text())
}
