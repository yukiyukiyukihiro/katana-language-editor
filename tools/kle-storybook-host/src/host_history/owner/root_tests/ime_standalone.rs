#![cfg(test)]

use super::super::fixture::TestResult;
use egui::{Event, ImeEvent};
use katana_language_editor::editing::ByteSelection;

#[path = "ime_standalone/driver.rs"]
mod driver;
use driver::Fixture;

pub(super) fn verify() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture
        .focus()
        .map_err(|error| format!("initial text focus: {error}"))?;
    let seed = fixture.host.state();
    let seed_ui = fixture.session.ui_selection_before_input();
    assert_preedit(&mut fixture)?;
    let edited = commit_ime(&mut fixture, &seed.text, seed.selection)?;
    let edited_ui = fixture.session.ui_selection_before_input();
    click_command(&mut fixture, "Undo").map_err(|error| format!("Undo command: {error}"))?;
    assert_document(&fixture, &seed.text, seed.selection, (0, 1))?;
    assert_eq!(
        fixture.session.ui_selection_before_input().snapshot(),
        seed_ui.snapshot()
    );
    click_command(&mut fixture, "Redo").map_err(|error| format!("Redo command: {error}"))?;
    assert_document(&fixture, &edited.0, edited.1, (1, 0))?;
    assert_eq!(
        fixture.session.ui_selection_before_input().snapshot(),
        edited_ui.snapshot()
    );
    Ok(())
}

fn assert_preedit(fixture: &mut Fixture) -> TestResult {
    let before_state = fixture.host.state();
    let pass = fixture
        .step(vec![Event::Ime(ImeEvent::Preedit {
            text: "かな".into(),
            active_range_chars: None,
        })])
        .map_err(|error| format!("preedit frame: {error}"))?;
    assert!(pass.before_present);
    assert!(pass.closed.ui_selection_after_input().snapshot().is_none());
    assert_eq!(fixture.host.state(), before_state);
    assert_eq!(
        (fixture.host.state().undo_len, fixture.host.state().redo_len),
        (0, 0)
    );
    fixture.assert_disk()
}

fn commit_ime(
    fixture: &mut Fixture,
    seed: &str,
    selection: ByteSelection,
) -> TestResult<(String, ByteSelection)> {
    let range = selection.range();
    let mut expected = seed.to_owned();
    expected.replace_range(range.clone(), "入力");
    let caret = range.start + "入力".len();
    let expected_selection = ByteSelection::new(caret, caret);
    fixture
        .step(vec![Event::Ime(ImeEvent::Commit("入力".into()))])
        .map_err(|error| format!("commit frame: {error}"))?;
    let stable = fixture
        .step(Vec::new())
        .map_err(|error| format!("post-commit stable frame: {error}"))?;
    assert!(stable.before_present);
    assert!(
        stable
            .closed
            .ui_selection_after_input()
            .snapshot()
            .is_some()
    );
    assert_document(fixture, &expected, expected_selection, (1, 0))?;
    Ok((expected, expected_selection))
}

fn assert_document(
    fixture: &Fixture,
    text: &str,
    selection: ByteSelection,
    counts: (usize, usize),
) -> TestResult {
    let state = fixture.host.state();
    assert_eq!(state.text, text);
    assert_eq!(state.selection, selection);
    assert_eq!((state.undo_len, state.redo_len), counts);
    assert!(
        fixture
            .host
            .shared()
            .borrow()
            .pending_history_restore
            .is_none()
    );
    assert!(fixture.host.last_effect_error().is_none());
    fixture.assert_disk()
}

fn click_command(fixture: &mut Fixture, label: &str) -> TestResult {
    let pass = fixture.step(Vec::new())?;
    let tree = pass
        .output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing actual command AX tree")?;
    let event = command_event(tree, label)?;
    fixture.step(vec![event])?;
    assert!(
        fixture
            .session
            .ui_selection_before_input()
            .snapshot()
            .is_some()
    );
    Ok(())
}

fn command_event(tree: &egui::accesskit::TreeUpdate, label: &str) -> TestResult<Event> {
    let mut matches = tree.nodes.iter().filter_map(|(id, node)| {
        (node.role() == egui::accesskit::Role::Button
            && node.label() == Some(label)
            && !node.is_disabled())
        .then_some(*id)
    });
    let target_node = matches
        .next()
        .ok_or("enabled actual history command missing")?;
    assert!(matches.next().is_none(), "history command must be unique");
    Ok(Event::AccessKitActionRequest(
        egui::accesskit::ActionRequest {
            target_tree: egui::accesskit::TreeId::ROOT,
            target_node,
            action: egui::accesskit::Action::Click,
            data: None,
        },
    ))
}
