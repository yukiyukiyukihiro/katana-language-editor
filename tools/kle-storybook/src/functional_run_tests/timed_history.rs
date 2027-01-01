#![cfg(test)]

use super::TestResult;
use crate::functional_run::FunctionalRunState;

mod driver;
use driver::{
    FIRST_TIME, IDLE_TIME, NAVIGATION_STEP, NAVIGATION_TIME, NEXT_TIME, PREFERRED_DOWN_TIME,
    PREFERRED_IDLE_TIME, PREFERRED_TEXT_TIME, PREFERRED_UNDO_TIME, SEED, STABLE_TEXT_TIME,
    STABLE_UNDO_TIME, Scenario, UNDO_TIME,
};

const FIRST_LINE_END: usize = 6;
const SHORT_LINE_END: usize = 8;
const EDITED_SHORT_LINE_END: usize = 9;
const LAST_LINE_END: usize = 15;
const HORIZONTAL_START_DELAY: f64 = 0.2;
const FIRST_DOWN_DELAY: f64 = 0.9;
const PREFERRED_COLUMN_DOCUMENT: &str = "abcdef\nx\nabcdef";

fn setup() -> TestResult<Scenario> {
    seeded(Scenario::new(SEED)?)
}

fn seeded(mut scenario: Scenario) -> TestResult<Scenario> {
    scenario.focus_and_select()?;
    scenario.check(SEED, 0..SEED.len())?;
    scenario.frame(FIRST_TIME, vec![egui::Event::Text("a".into())])?;
    scenario.check_input_text("a");
    scenario.check("a", 1..1)?;
    Ok(scenario)
}

fn undo() -> Vec<egui::Event> {
    FunctionalRunState::key(egui::Key::Z, egui::Modifiers::COMMAND)
}

#[test]
fn undo_preserves_preferred_column_through_storybook_host() -> TestResult {
    let mut scenario = preferred_column_scenario()?;
    scenario.frame(PREFERRED_IDLE_TIME, Vec::new())?;
    scenario.check(PREFERRED_COLUMN_DOCUMENT, SHORT_LINE_END..SHORT_LINE_END)?;
    let edited = "abcdef\nx?\nabcdef";
    scenario.frame(PREFERRED_TEXT_TIME, vec![egui::Event::Text("?".into())])?;
    scenario.check_input_text(edited);
    scenario.check(edited, EDITED_SHORT_LINE_END..EDITED_SHORT_LINE_END)?;
    for (index, event) in undo().into_iter().enumerate() {
        scenario.frame(PREFERRED_UNDO_TIME + index as f64 * 0.01, vec![event])?;
        scenario.check(PREFERRED_COLUMN_DOCUMENT, SHORT_LINE_END..SHORT_LINE_END)?;
    }
    assert_preferred_column_after_down(&mut scenario)
}

#[test]
fn down_without_undo_preserves_preferred_column_through_storybook_host() -> TestResult {
    let mut scenario = preferred_column_scenario()?;
    assert_preferred_column_after_down(&mut scenario)
}

fn preferred_column_scenario() -> TestResult<Scenario> {
    let mut scenario = Scenario::new(PREFERRED_COLUMN_DOCUMENT)?;
    scenario.focus_and_select()?;
    move_to_short_line_end(&mut scenario, PREFERRED_COLUMN_DOCUMENT)?;
    Ok(scenario)
}

fn assert_preferred_column_after_down(scenario: &mut Scenario) -> TestResult {
    scenario.frame(
        PREFERRED_DOWN_TIME,
        FunctionalRunState::key(egui::Key::ArrowDown, egui::Modifiers::default()),
    )?;
    scenario.check(PREFERRED_COLUMN_DOCUMENT, LAST_LINE_END..LAST_LINE_END)
}

fn move_to_short_line_end(scenario: &mut Scenario, document: &str) -> TestResult {
    scenario.check(document, 0..document.len())?;
    let plain = egui::Modifiers::default();
    scenario.frame(
        NAVIGATION_TIME,
        FunctionalRunState::key(egui::Key::ArrowLeft, plain),
    )?;
    scenario.check(document, 0..0)?;
    for index in 0..FIRST_LINE_END {
        let time = NAVIGATION_TIME + HORIZONTAL_START_DELAY + index as f64 * NAVIGATION_STEP;
        scenario.frame(time, FunctionalRunState::key(egui::Key::ArrowRight, plain))?;
    }
    scenario.check(document, FIRST_LINE_END..FIRST_LINE_END)?;
    scenario.frame(
        NAVIGATION_TIME + FIRST_DOWN_DELAY,
        FunctionalRunState::key(egui::Key::ArrowDown, plain),
    )?;
    scenario.check(document, SHORT_LINE_END..SHORT_LINE_END)
}

#[test]
fn rapid_input_undo_restores_seed_through_storybook_host() -> TestResult {
    let mut scenario = setup()?;
    scenario.frame(NEXT_TIME, vec![egui::Event::Text("b".into())])?;
    scenario.check_input_text("ab");
    scenario.check("ab", 2..2)?;
    scenario.frame(UNDO_TIME, undo())?;
    scenario.check(SEED, 0..SEED.len())
}

#[test]
fn focused_idle_splits_undo_history_through_storybook_host() -> TestResult {
    let mut scenario = setup()?;
    scenario.frame(IDLE_TIME, Vec::new())?;
    scenario.check("a", 1..1)?;
    scenario.frame(STABLE_TEXT_TIME, vec![egui::Event::Text("b".into())])?;
    scenario.check_input_text("ab");
    scenario.check("ab", 2..2)?;
    scenario.frame(STABLE_UNDO_TIME, undo())?;
    scenario.check("a", 1..1)
}

fn same_frame(trailing: bool, expected: &str) -> TestResult {
    let mut scenario = setup()?;
    let mut events = vec![egui::Event::Text("b".into())];
    events.extend(undo());
    if trailing {
        events.push(egui::Event::Text("c".into()));
    }
    scenario.frame(NEXT_TIME, events)?;
    scenario.check_input_text(expected);
    let selection = if trailing { 1..1 } else { 0..SEED.len() };
    scenario.check(expected, selection)
}

#[test]
fn same_frame_text_then_undo_restores_seed() -> TestResult {
    let mut scenario = setup()?;
    terminal_undo(&mut scenario, NEXT_TIME, SEED, 0..SEED.len())?;
    scenario.frame(
        UNDO_TIME,
        FunctionalRunState::key(
            egui::Key::Z,
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
        ),
    )?;
    scenario.check("ab", 2..2)
}

#[test]
fn focused_idle_then_terminal_undo_restores_a() -> TestResult {
    let mut scenario = setup()?;
    scenario.frame(IDLE_TIME, Vec::new())?;
    scenario.check("a", 1..1)?;
    terminal_undo(&mut scenario, STABLE_TEXT_TIME, "a", 1..1)
}

fn terminal_undo(
    scenario: &mut Scenario,
    time: f64,
    expected: &str,
    selection: std::ops::Range<usize>,
) -> TestResult {
    let mut events = vec![egui::Event::Text("b".into())];
    events.extend(undo());
    let mut deferred = seeded(Scenario::deferred(SEED)?)?;
    if time == STABLE_TEXT_TIME {
        deferred.frame(IDLE_TIME, Vec::new())?;
        deferred.check("a", 1..1)?;
    }
    deferred.frame(time, events.clone())?;
    deferred.check_input_text("ab");
    deferred.check(expected, selection.clone())?;
    scenario.frame(time, events)?;
    scenario.check_input_text(expected);
    scenario.check(expected, selection)
}

#[test]
fn same_frame_text_undo_text_ends_in_c() -> TestResult {
    same_frame(true, "c")
}

#[test]
fn rejected_mixed_history_frame_preserves_document_and_allows_later_undo() -> TestResult {
    let mut scenario = seeded(Scenario::deferred(SEED)?)?;
    let mut events = vec![egui::Event::Text("b".into())];
    events.extend(undo());
    events.push(egui::Event::Text("c".into()));
    scenario.frame(NEXT_TIME, events)?;
    scenario.check_input_text("abc");
    scenario.check_document("a", 1..1, false)?;
    scenario.frame(UNDO_TIME, undo())?;
    scenario.check(SEED, 0..SEED.len())
}
