use super::{Undoer, assert_latest_point, assert_state, state};

#[test]
fn idle_initial_feeds_do_not_create_history_or_flux() {
    let initial = state("日本語\u{2b50}\u{fe0f}", 5, 5);
    let mut undoer = Undoer::default();
    for time in [0.0, 0.0, 0.999, 1.0, 30.0, 100.0] {
        undoer.feed_state(time, &initial);
        assert!(!undoer.is_in_flux());
        assert!(!undoer.has_undo(&initial));
        assert!(!undoer.has_redo(&initial));
    }
}

#[test]
fn row_affinity_alone_does_not_change_reference_checkpoint_equality() {
    let initial = state("text", 2, 2);
    let mut affinity = initial.clone();
    affinity.0.primary.prefer_next_row = true;
    affinity.0.secondary.prefer_next_row = true;
    assert_eq!(initial, affinity);
    let mut undoer = Undoer::default();
    undoer.add_undo(&initial);
    undoer.add_undo(&affinity);
    assert!(!undoer.has_undo(&affinity));
    let restored = undoer.undo(&state("other", 5, 5)).cloned();
    assert_state(restored.as_ref(), &initial);
    if let Some(restored) = restored {
        assert!(!restored.0.primary.prefer_next_row);
        assert!(!restored.0.secondary.prefer_next_row);
    }
}

#[test]
fn saved_horizontal_position_participates_in_reference_checkpoint_equality() {
    let initial = state("text", 2, 2);
    let mut moved = initial.clone();
    moved.0.h_pos = Some(4.0);
    assert_ne!(initial, moved);
    let mut undoer = Undoer::default();
    undoer.add_undo(&initial);
    undoer.add_undo(&moved);
    assert_latest_point(&undoer, &moved);
    assert_state(undoer.undo(&moved), &initial);
}
