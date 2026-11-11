#![cfg(test)]

use super::*;
use crate::functional_run::FunctionalRunState;

fn same_frame_events(trailing_text: bool) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::Text("b".into())];
    events.extend(FunctionalRunState::key(
        egui::Key::Z,
        egui::Modifiers::COMMAND,
    ));
    if trailing_text {
        events.push(egui::Event::Text("c".into()));
    }
    events
}

fn same_frame_order(trailing_text: bool, expected: &str) -> TestResult {
    let (host, mut editor, context) = fixture()?;
    observe(
        &context,
        &mut editor,
        &host,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
        false,
    )?;
    assert_eq!(host.state().text, "a");
    let passes = observe(
        &context,
        &mut editor,
        &host,
        input(NEXT_TIME, same_frame_events(trailing_text)),
        false,
    )?;
    let final_pass = passes.last().ok_or("no final pass")?;
    assert_eq!(final_pass.before_text, "a");
    verify_before(final_pass, KucUiSelectionAvailability::FocusedEditable);
    verify_after(final_pass, if trailing_text { "abc" } else { "ab" });
    verify_host(final_pass, &host, expected);
    Ok(())
}

#[test]
fn same_frame_text_then_undo_uses_fixed_source_order() -> TestResult {
    same_frame_order(false, SEED)
}

#[test]
fn same_frame_text_undo_text_uses_fixed_source_order() -> TestResult {
    same_frame_order(true, "c")
}
