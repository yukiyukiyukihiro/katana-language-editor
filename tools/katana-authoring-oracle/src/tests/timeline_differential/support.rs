use egui::{text::CCursor, text_selection::CCursorRange, util::undoer::Undoer};
use katana_language_editor::editing::EditingTimeline;

use super::observations::{assert_exact, assert_observations};

pub(super) type State = (CCursorRange, String);

#[derive(Clone, Copy, Debug)]
pub(super) enum Op {
    Feed(f64, usize),
    Checkpoint(usize),
    Undo(usize),
    Redo(usize),
    UndoCurrent,
    RedoCurrent,
}

pub(super) fn state(
    text: &str,
    primary: usize,
    secondary: usize,
    h_pos: Option<f32>,
    affinity: bool,
) -> State {
    let mut range = CCursorRange::two(CCursor::new(secondary), CCursor::new(primary));
    range.primary.prefer_next_row = affinity;
    range.secondary.prefer_next_row = !affinity;
    range.h_pos = h_pos;
    (range, text.to_owned())
}

fn feed(
    core: &mut EditingTimeline<State>,
    reference: &mut Undoer<State>,
    current: &State,
    time: f64,
    context: &str,
) -> State {
    let result = core.feed_state(time, current);
    assert!(result.is_ok(), "{context}: core feed failed: {result:?}");
    reference.feed_state(time, current);
    current.clone()
}

fn checkpoint(
    core: &mut EditingTimeline<State>,
    reference: &mut Undoer<State>,
    current: &State,
) -> State {
    core.checkpoint(current);
    reference.add_undo(current);
    current.clone()
}

fn undo(
    core: &mut EditingTimeline<State>,
    reference: &mut Undoer<State>,
    current: &State,
    context: &str,
) -> State {
    let actual = core.undo(current);
    let expected = reference.undo(current).cloned();
    assert_exact(actual.as_ref(), expected.as_ref(), context);
    match actual {
        Some(restored) => restored,
        None => current.clone(),
    }
}

fn redo(
    core: &mut EditingTimeline<State>,
    reference: &mut Undoer<State>,
    current: &State,
    context: &str,
) -> State {
    let actual = core.redo(current);
    let expected = reference.redo(current).cloned();
    assert_exact(actual.as_ref(), expected.as_ref(), context);
    match actual {
        Some(restored) => restored,
        None => current.clone(),
    }
}

fn apply(
    core: &mut EditingTimeline<State>,
    reference: &mut Undoer<State>,
    states: &[State],
    current: &State,
    operation: Op,
    context: &str,
) -> State {
    match operation {
        Op::Feed(time, index) => feed(core, reference, &states[index], time, context),
        Op::Checkpoint(index) => checkpoint(core, reference, &states[index]),
        Op::Undo(index) => undo(core, reference, &states[index], context),
        Op::Redo(index) => redo(core, reference, &states[index], context),
        Op::UndoCurrent => undo(core, reference, current, context),
        Op::RedoCurrent => redo(core, reference, current, context),
    }
}

pub(super) fn run(case: &str, states: &[State], operations: &[Op]) -> State {
    let mut core = EditingTimeline::new();
    let mut reference = Undoer::default();
    let mut current = states[0].clone();
    assert_observations(
        &core,
        &reference,
        states,
        &current,
        &format!("{case}: initial"),
    );
    for (step, operation) in operations.iter().enumerate() {
        let context = format!("{case} step {step}: {operation:?}");
        current = apply(
            &mut core,
            &mut reference,
            states,
            &current,
            *operation,
            &context,
        );
        assert_observations(&core, &reference, states, &current, &context);
    }
    current
}
