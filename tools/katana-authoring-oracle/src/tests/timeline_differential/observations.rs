use egui::util::undoer::Undoer;
use katana_language_editor::editing::EditingTimeline;

use super::support::State;

fn exact(left: &State, right: &State) -> bool {
    left.1 == right.1
        && left.0.primary.index == right.0.primary.index
        && left.0.secondary.index == right.0.secondary.index
        && left.0.primary.prefer_next_row == right.0.primary.prefer_next_row
        && left.0.secondary.prefer_next_row == right.0.secondary.prefer_next_row
        && left.0.h_pos == right.0.h_pos
}

pub(super) fn assert_exact(actual: Option<&State>, expected: Option<&State>, context: &str) {
    match (actual, expected) {
        (Some(actual), Some(expected)) => assert!(
            exact(actual, expected),
            "{context}: actual {actual:?}, expected {expected:?}"
        ),
        (None, None) => {}
        (actual, expected) => {
            assert_eq!(actual.is_some(), expected.is_some(), "{context}: presence")
        }
    }
}

fn assert_flags(
    core: &EditingTimeline<State>,
    reference: &Undoer<State>,
    current: &State,
    context: &str,
) {
    assert_eq!(core.is_in_flux(), reference.is_in_flux(), "{context}: flux");
    assert_eq!(
        core.has_undo(current),
        reference.has_undo(current),
        "{context}: undo {current:?}"
    );
    assert_eq!(
        core.has_redo(current),
        reference.has_redo(current),
        "{context}: redo {current:?}"
    );
}

fn assert_after_probe(
    core: &EditingTimeline<State>,
    reference: &Undoer<State>,
    states: &[State],
    current: &State,
    actual: Option<&State>,
    expected: Option<&State>,
    context: &str,
) {
    assert_exact(actual, expected, context);
    let restored = match actual {
        Some(restored) => restored,
        None => current,
    };
    assert_flags(core, reference, restored, context);
    for candidate in states {
        assert_flags(core, reference, candidate, context);
    }
}

fn compare_undo(
    core: &EditingTimeline<State>,
    reference: &Undoer<State>,
    states: &[State],
    candidate: &State,
    context: &str,
) {
    let mut core_probe = core.clone();
    let mut reference_probe = reference.clone();
    let actual = core_probe.undo(candidate);
    let expected = reference_probe.undo(candidate).cloned();
    let context = format!("{context}: probe Undo({candidate:?})");
    assert_after_probe(
        &core_probe,
        &reference_probe,
        states,
        candidate,
        actual.as_ref(),
        expected.as_ref(),
        &context,
    );
}

fn compare_redo(
    core: &EditingTimeline<State>,
    reference: &Undoer<State>,
    states: &[State],
    candidate: &State,
    context: &str,
) {
    let mut core_probe = core.clone();
    let mut reference_probe = reference.clone();
    let actual = core_probe.redo(candidate);
    let expected = reference_probe.redo(candidate).cloned();
    let context = format!("{context}: probe Redo({candidate:?})");
    assert_after_probe(
        &core_probe,
        &reference_probe,
        states,
        candidate,
        actual.as_ref(),
        expected.as_ref(),
        &context,
    );
}

pub(super) fn assert_observations(
    core: &EditingTimeline<State>,
    reference: &Undoer<State>,
    states: &[State],
    current: &State,
    context: &str,
) {
    assert_flags(core, reference, current, context);
    for candidate in states {
        assert_flags(core, reference, candidate, context);
        compare_undo(core, reference, states, candidate, context);
        compare_redo(core, reference, states, candidate, context);
    }
}
