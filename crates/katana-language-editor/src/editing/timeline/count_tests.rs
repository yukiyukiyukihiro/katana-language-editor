use super::EditingTimeline;

#[test]
fn empty_timeline_has_no_counts() {
    let timeline = EditingTimeline::<i32>::new();
    assert_eq!(timeline.undo_len(&0), 0);
    assert_eq!(timeline.redo_len(&0), 0);
}

#[test]
fn initial_stable_state_has_no_undo() {
    let mut timeline = EditingTimeline::new();
    timeline.checkpoint(&1);
    assert_eq!(timeline.undo_len(&1), 0);
    assert_eq!(timeline.redo_len(&1), 0);
}

#[test]
fn unsettled_current_state_counts_as_an_undo_point() {
    let mut timeline = EditingTimeline::new();
    assert!(timeline.feed_state(0.0, &1).is_ok());
    assert!(timeline.feed_state(0.1, &2).is_ok());
    assert_eq!(timeline.undo_len(&2), 1);
    assert_eq!(timeline.redo_len(&2), 0);
}

#[test]
fn undo_and_redo_round_trip_counts() {
    let mut timeline = EditingTimeline::new();
    timeline.checkpoint(&1);
    timeline.checkpoint(&2);
    assert_eq!(timeline.undo(&2), Some(1));
    assert_eq!(timeline.undo_len(&1), 0);
    assert_eq!(timeline.redo_len(&1), 1);
    assert_eq!(timeline.redo(&1), Some(2));
    assert_eq!(timeline.undo_len(&2), 1);
    assert_eq!(timeline.redo_len(&2), 0);
}

#[test]
fn divergent_query_does_not_mutate_redo_history() {
    let mut timeline = EditingTimeline::new();
    timeline.checkpoint(&1);
    timeline.checkpoint(&2);
    assert_eq!(timeline.undo(&2), Some(1));
    assert_eq!(timeline.redo_len(&9), 0);
    assert_eq!(timeline.redo_len(&1), 1);
}

#[test]
fn branched_edit_clears_redo_history() {
    let mut timeline = EditingTimeline::new();
    timeline.checkpoint(&1);
    timeline.checkpoint(&2);
    assert_eq!(timeline.undo(&2), Some(1));
    assert!(timeline.feed_state(0.0, &3).is_ok());
    assert_eq!(timeline.redo_len(&1), 0);
}

#[test]
fn counts_respect_checkpoint_capacity() {
    let mut timeline = EditingTimeline::new();
    for state in 0..150 {
        timeline.checkpoint(&state);
    }
    assert_eq!(timeline.undo_len(&149), 99);
    assert_eq!(timeline.undo_len(&150), 100);
}

#[test]
fn cloned_timeline_counts_match_and_transitions_are_independent() {
    let mut timeline = EditingTimeline::new();
    timeline.checkpoint(&1);
    timeline.checkpoint(&2);
    assert_eq!(timeline.undo(&2), Some(1));
    let mut cloned = timeline.clone();
    assert_eq!(cloned.undo_len(&1), timeline.undo_len(&1));
    assert_eq!(cloned.redo_len(&1), timeline.redo_len(&1));
    assert_eq!(cloned.redo(&1), Some(2));
    assert_eq!(cloned.redo_len(&2), 0);
    assert_eq!(timeline.redo_len(&1), 1);
}
