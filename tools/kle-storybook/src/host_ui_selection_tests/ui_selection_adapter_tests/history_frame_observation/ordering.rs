#![cfg(test)]

use super::*;
use crate::functional_run::FunctionalRunState;

#[path = "ordering/terminal.rs"]
mod terminal;

pub(super) fn same_frame_events(trailing_text: bool) -> Vec<egui::Event> {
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

fn edited() -> TestResult<(
    FunctionalEditorHost,
    crate::host_types::StorybookHost,
    egui::Context,
)> {
    let (host, mut storybook, context) = standalone::fixture()?;
    standalone::observe(
        &context,
        &mut storybook,
        &host,
        input(FIRST_TIME, vec![egui::Event::Text("a".into())]),
        false,
    )?;
    assert_eq!(host.state().text, "a");
    Ok((host, storybook, context))
}

fn same_frame_order(trailing_text: bool, expected: &str) -> TestResult {
    let (host, mut storybook, context) = edited()?;
    let (final_pass, _) = standalone::observe(
        &context,
        &mut storybook,
        &host,
        input(NEXT_TIME, same_frame_events(trailing_text)),
        false,
    )?;
    assert_eq!(final_pass.before_text, "a");
    verify_before(&final_pass, KucUiSelectionAvailability::FocusedEditable);
    verify_after(&final_pass, if trailing_text { "c" } else { "ab" });
    verify_host(&final_pass, &host, expected);
    Ok(())
}

#[test]
fn same_frame_text_then_undo_uses_fixed_source_order() -> TestResult {
    same_frame_order(false, SEED)
}

#[test]
fn workspace_terminal_undo_restores_seed_and_redo_once() -> TestResult {
    terminal::verify()
}

#[test]
fn same_frame_text_undo_text_uses_fixed_source_order() -> TestResult {
    same_frame_order(true, "c")
}

#[test]
fn discarded_ordered_frame_applies_utf8_suffix_once() -> TestResult {
    let (host, mut storybook, context) = edited()?;
    let passes = NonZeroUsize::new(DISCARD_PASSES).ok_or("invalid pass count")?;
    context.options_mut(|options| options.max_passes = passes);
    let mut events = same_frame_events(false);
    let suffix = "続";
    events.push(egui::Event::Text(suffix.into()));
    let (pass, observations) = standalone::observe(
        &context,
        &mut storybook,
        &host,
        input(NEXT_TIME, events),
        true,
    )?;
    assert_eq!(observations.len(), DISCARD_PASSES);
    verify_discarded(&observations[0]);
    verify_before(&pass, KucUiSelectionAvailability::Hidden);
    verify_after(&pass, suffix);
    verify_host(&pass, &host, suffix);
    assert_eq!(
        host.state().selection,
        ByteSelection::new(suffix.len(), suffix.len())
    );
    assert_eq!((host.state().undo_len, host.state().redo_len), (1, 0));
    Ok(())
}

#[test]
fn redo_at_second_boundary_precedes_following_text() -> TestResult {
    let (host, mut storybook, context) = edited()?;
    let mut events = same_frame_events(false);
    events.extend(FunctionalRunState::key(
        egui::Key::Z,
        egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
    ));
    events.push(egui::Event::Text("c".into()));
    let (pass, _) = standalone::observe(
        &context,
        &mut storybook,
        &host,
        input(NEXT_TIME, events),
        false,
    )?;
    verify_after(&pass, "abc");
    verify_host(&pass, &host, "abc");
    assert_eq!(host.state().selection, ByteSelection::new(3, 3));
    assert_eq!(host.state().redo_len, 0);
    Ok(())
}
