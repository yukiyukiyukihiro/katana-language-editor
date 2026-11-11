use egui::{text::CCursor, text_selection::CCursorRange, util::undoer::Undoer};

type State = (CCursorRange, String);

#[path = "undo_reference/identity.rs"]
mod identity;

fn state(text: &str, primary: usize, secondary: usize) -> State {
    (
        CCursorRange::two(CCursor::new(secondary), CCursor::new(primary)),
        text.to_owned(),
    )
}

fn assert_state(actual: Option<&State>, expected: &State) {
    assert_eq!(actual, Some(expected));
}

fn assert_latest_point(undoer: &Undoer<State>, expected: &State) {
    let mut copy = undoer.clone();
    let probe = state("probe", 5, 5);
    assert_state(copy.undo(&probe), expected);
}

#[test]
fn initial_feed_and_same_time_pre_post_feed_are_reference_behavior() {
    let initial = state("", 0, 0);
    let before = state("日", 1, 0);
    let after = state("日本", 2, 0);
    let mut undoer = Undoer::default();

    undoer.feed_state(4.0, &initial);
    assert!(!undoer.has_undo(&initial));
    assert!(!undoer.has_redo(&initial));
    assert!(!undoer.is_in_flux());
    undoer.feed_state(5.0, &before);
    undoer.feed_state(5.0, &after);
    assert!(undoer.is_in_flux());
    assert!(undoer.has_undo(&after));
    assert_latest_point(&undoer, &initial);

    assert_state(undoer.undo(&after), &initial);
    assert!(undoer.has_redo(&initial));
    assert_state(undoer.redo(&initial), &after);
    assert!(!undoer.has_redo(&after));
}

#[test]
fn stable_time_creates_point_before_and_at_boundary() {
    let initial = state("", 0, 0);
    let changing = state("a", 1, 0);
    let mut undoer = Undoer::default();
    undoer.feed_state(0.0, &initial);
    undoer.feed_state(1.0, &changing);
    undoer.feed_state(1.999, &changing);
    assert!(undoer.is_in_flux());
    assert!(undoer.has_undo(&changing));
    assert_latest_point(&undoer, &initial);
    undoer.feed_state(2.0, &changing);
    assert!(!undoer.is_in_flux());
    assert!(undoer.has_undo(&changing));
    assert_latest_point(&undoer, &changing);
    assert_state(undoer.undo(&changing), &initial);
}

#[test]
fn autosave_boundary_applies_only_while_state_keeps_changing() {
    let initial = state("", 0, 0);
    let first = state("a", 1, 0);
    let second = state("ab", 2, 0);
    let third = state("abc", 3, 0);
    let mut undoer = Undoer::default();
    undoer.feed_state(0.0, &initial);
    undoer.feed_state(1.0, &first);
    undoer.feed_state(30.999, &second);
    assert!(undoer.has_undo(&second));
    assert_latest_point(&undoer, &initial);
    undoer.feed_state(31.0, &third);
    assert!(undoer.has_undo(&third));
    assert_latest_point(&undoer, &third);
    assert_state(undoer.undo(&third), &initial);
    assert!(undoer.has_redo(&initial));
    assert_state(undoer.redo(&initial), &third);
}

#[test]
fn unchanged_flux_uses_stable_threshold_instead_of_autosave() {
    let initial = state("", 0, 0);
    let changing = state("a", 1, 0);
    let mut undoer = Undoer::with_settings(egui::util::undoer::Settings {
        stable_time: 100.0,
        ..Default::default()
    });
    undoer.feed_state(0.0, &initial);
    undoer.feed_state(1.0, &changing);
    undoer.feed_state(31.0, &changing);
    assert!(undoer.is_in_flux());
    assert!(undoer.has_undo(&changing));
    assert_latest_point(&undoer, &initial);
    undoer.feed_state(101.0, &changing);
    assert!(!undoer.is_in_flux());
    assert_latest_point(&undoer, &changing);
}

#[test]
fn selection_only_state_change_is_undoable_and_changes_redo_availability() {
    let collapsed = state("日本語", 2, 2);
    let reversed = state("日本語", 1, 3);
    let mut undoer = Undoer::default();
    undoer.feed_state(0.0, &collapsed);
    undoer.add_undo(&reversed);
    assert!(undoer.has_undo(&reversed));
    assert_state(undoer.undo(&reversed), &collapsed);
    assert!(undoer.has_redo(&collapsed));
    assert_state(undoer.redo(&collapsed), &reversed);
    assert!(!undoer.has_redo(&reversed));
}

#[test]
fn add_undo_deduplicates_adjacent_states_and_retains_latest_hundred() {
    let mut undoer = Undoer::default();
    let first = state("同", 1, 0);
    undoer.add_undo(&first);
    undoer.add_undo(&first);
    assert!(!undoer.has_undo(&first));
    for index in 0..101 {
        let current = state(&format!("{index}"), 0, 0);
        undoer.add_undo(&current);
    }

    let mut current = state("100", 0, 0);
    for expected in (1..100).rev() {
        let expected = state(&format!("{expected}"), 0, 0);
        let actual = undoer.undo(&current).cloned();
        assert_eq!(actual, Some(expected.clone()));
        if let Some(restored) = actual {
            current = restored;
        }
        assert!(undoer.has_redo(&expected));
    }
    let oldest_retained = state("1", 0, 0);
    assert!(!undoer.has_undo(&oldest_retained));
}

#[test]
fn unicode_text_and_reversed_cursor_direction_restore_exactly() {
    let initial = state("日本語\u{2b50}\u{fe0f}", 1, 5);
    let edited = state("日本語\u{2b50}\u{fe0f}追", 0, 6);
    let mut undoer = Undoer::default();
    undoer.add_undo(&initial);
    undoer.add_undo(&edited);

    assert_state(undoer.undo(&edited), &initial);
    assert_eq!(initial.0.primary.index, 1.into());
    assert_eq!(initial.0.secondary.index, 5.into());
    assert_state(undoer.redo(&initial), &edited);
    assert_eq!(edited.0.primary.index, 0.into());
    assert_eq!(edited.0.secondary.index, 6.into());
}

#[test]
fn changed_current_state_clears_redo_branch() {
    let initial = state("a", 1, 0);
    let next = state("ab", 2, 0);
    let branch = state("ac", 2, 0);
    let mut undoer = Undoer::default();
    undoer.add_undo(&initial);
    undoer.add_undo(&next);
    assert_state(undoer.undo(&next), &initial);
    assert!(undoer.has_redo(&initial));
    assert_eq!(undoer.redo(&branch), None);
    assert!(!undoer.has_redo(&initial));
}
