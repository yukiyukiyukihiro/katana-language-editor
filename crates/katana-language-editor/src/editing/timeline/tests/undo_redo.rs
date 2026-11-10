use super::super::EditingTimeline;

#[test]
fn undo_and_redo_return_states_in_order() -> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.checkpoint(&"a");
    history.checkpoint(&"b");
    history.checkpoint(&"c");
    assert_eq!(history.undo(&"c"), Some("b"));
    assert_eq!(history.undo(&"b"), Some("a"));
    assert!(history.has_redo(&"a"));
    assert_eq!(history.redo(&"a"), Some("b"));
    assert_eq!(history.redo(&"b"), Some("c"));
    assert!(!history.has_redo(&"c"));
    Ok(())
}

#[test]
fn undo_of_uncheckpointed_current_state_keeps_latest_point() {
    let mut history = EditingTimeline::new();
    history.checkpoint(&"before");
    assert_eq!(history.undo(&"external"), Some("before"));
    assert_eq!(history.redo(&"before"), Some("external"));
}

#[test]
fn selection_only_state_is_preserved_without_payload_interpretation() {
    let mut history = EditingTimeline::new();
    let before = ("same text", (2, 5));
    let after = ("same text", (5, 2));
    history.checkpoint(&before);
    history.checkpoint(&after);
    assert_eq!(history.undo(&after), Some(before));
    assert_eq!(history.redo(&before), Some(after));
}

#[test]
fn checkpoint_deduplicates_without_clearing_redo() {
    let mut history = EditingTimeline::new();
    history.checkpoint(&1);
    history.checkpoint(&2);
    assert_eq!(history.undo(&2), Some(1));
    history.checkpoint(&1);
    assert!(!history.has_redo(&0));
    assert!(history.has_redo(&1));
    assert_eq!(history.redo(&1), Some(2));
}

#[test]
fn changed_current_state_discards_redo_branch() {
    let mut history = EditingTimeline::new();
    history.checkpoint(&1);
    history.checkpoint(&2);
    assert_eq!(history.undo(&2), Some(1));
    assert_eq!(history.redo(&99), None);
    assert!(!history.has_redo(&1));
}

#[test]
fn equal_current_feed_retains_redo_branch() -> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(0.0, &1)?;
    history.checkpoint(&2);
    assert_eq!(history.undo(&2), Some(1));
    history.feed_state(0.0, &1)?;
    assert!(history.has_redo(&1));
    Ok(())
}
#[test]
fn clear_redo_preserves_checkpoints() {
    let mut timeline = super::super::EditingTimeline::new();
    timeline.checkpoint(&1);
    timeline.checkpoint(&2);
    timeline.checkpoint(&3);
    assert_eq!(timeline.undo(&3), Some(2));
    timeline.clear_redo();
    assert_eq!(timeline.redo_len(&2), 0);
    assert_eq!(timeline.undo_len(&2), 1);
    assert_eq!(timeline.undo(&2), Some(1));
}

#[test]
fn clear_redo_preserves_flux_and_the_observed_clock() -> Result<(), super::super::HistoryTimeError>
{
    let mut history = EditingTimeline::new();
    history.feed_state(1.0, &"a")?;
    history.feed_state(1.1, &"b")?;
    assert!(history.is_in_flux());
    history.clear_redo();
    assert!(history.is_in_flux());
    assert_eq!(history.undo_len(&"b"), 1);
    assert_eq!(
        history.feed_state(1.0, &"b"),
        Err(super::super::HistoryTimeError::TimeWentBackwards)
    );
    Ok(())
}
