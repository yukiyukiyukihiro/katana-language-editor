#![cfg(test)]

use super::fixture::TestResult;
use super::idle_editor::IdleFixture as Fixture;
use crate::history_input::HistoryObservationFeeder;
use egui::{Event, ImeEvent, Key, Modifiers};
use katana_language_editor::editing::{ByteSelection, EditTransaction};
use std::fs;

#[path = "idle_completion_probe.rs"]
mod completion_probe;

#[test]
fn actual_root_selection_idle_keeps_zero_history_entries() -> TestResult {
    let (mut fixture, mut dispatch) = Fixture::idle()?;
    let disk = fs::read(&fixture.path)?;
    let observation = fixture.idle_observation(&mut dispatch, key(Key::ArrowLeft))?;
    let (before, after) = observation.idle_snapshots()?;
    assert_ne!(
        before, after,
        "actual selection movement must change the UI proof"
    );
    feed_idle(&fixture, observation)?;
    assert_idle_state(&fixture, &disk)
}

#[test]
fn actual_ime_preedit_before_observation_allows_later_undo() -> TestResult {
    let (mut fixture, mut dispatch) = Fixture::idle()?;
    let seed = fixture.host.state();
    let disk = fs::read(&fixture.path)?;
    let completion = completion_probe::Seed::capture(&fixture)?;
    let observation = fixture.idle_observation(&mut dispatch, preedit())?;
    assert!(observation.snapshots().is_err());
    let (before, after) = observation.idle_snapshots()?;
    assert!(before.is_some() && after.is_none());
    completion.assert_before_preedit(before);
    feed_idle(&fixture, observation)?;
    assert_eq!(fixture.host.state(), seed);
    assert_idle_state(&fixture, &disk)?;
    commit(&fixture)?;
    completion_probe::cancel_after_manual_edit(&mut fixture, &mut dispatch)?;
    let final_observation = fixture.idle_observation(&mut dispatch, Vec::new())?;
    completion_probe::require_stable_pair(&final_observation)?;
    feed_idle(&fixture, final_observation)?;
    let _next = fixture
        .host
        .history_next_stable_observation_time(fixture.binding)?;
    assert_eq!(fixture.host.state().undo_len, 1);
    completion_probe::undo_and_verify(&mut fixture, &mut dispatch, &completion)?;
    Ok(())
}

fn feed_idle(fixture: &Fixture, observation: crate::HistoryObservation) -> TestResult {
    let shared = fixture.host.shared();
    let mut state = shared.borrow_mut();
    HistoryObservationFeeder::idle(&mut state, observation)?;
    Ok(())
}

fn assert_idle_state(fixture: &Fixture, disk: &[u8]) -> TestResult {
    assert_eq!(
        (fixture.host.state().undo_len, fixture.host.state().redo_len),
        (0, 0)
    );
    assert_eq!(fs::read(&fixture.path)?, disk);
    Ok(())
}

fn key(key: Key) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        })
        .into()
}

fn preedit() -> Vec<Event> {
    vec![Event::Ime(ImeEvent::Preedit {
        text: "かな".into(),
        active_range_chars: None,
    })]
}

fn commit(fixture: &Fixture) -> TestResult {
    let shared = fixture.host.shared();
    let mut state = shared.borrow_mut();
    let before = state.snapshot().clone();
    let text = format!("{}入力", before.text());
    let transaction =
        EditTransaction::new(&before, &text, ByteSelection::new(text.len(), text.len()))?;
    state.apply_transaction(transaction)?;
    Ok(())
}

#[path = "ime_standalone.rs"]
mod ime_standalone;

#[test]
fn actual_ime_sealed_completion_restores_same_root_undo_and_redo() -> TestResult {
    ime_standalone::verify()
}
