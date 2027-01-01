use super::super::EditingTimeline;

#[test]
fn first_feed_creates_point_and_equal_feed_clears_flux()
-> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::new();
    assert!(!history.has_undo(&0));
    history.feed_state(0.0, &0)?;
    assert!(!history.has_undo(&0));
    history.feed_state(0.0, &1)?;
    assert!(history.is_in_flux());
    history.feed_state(0.0, &0)?;
    assert!(!history.is_in_flux());
    Ok(())
}

#[test]
fn stable_checkpoint_uses_one_second_f32_boundary() -> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(0.0, &0)?;
    history.feed_state(1.0, &1)?;
    history.feed_state(1.999, &1)?;
    assert!(history.has_undo(&1));
    assert_eq!(history.points.back(), Some(&0));
    history.feed_state(2.0, &1)?;
    assert_eq!(history.points.back(), Some(&1));
    assert!(history.has_undo(&1));
    assert!(!history.is_in_flux());
    Ok(())
}

#[test]
fn changing_flux_autosaves_at_thirty_seconds() -> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(0.0, &0)?;
    history.feed_state(0.0, &1)?;
    history.feed_state(29.999, &2)?;
    assert!(history.has_undo(&2));
    assert_eq!(history.points.back(), Some(&0));
    history.feed_state(30.0, &3)?;
    assert_eq!(history.points.back(), Some(&3));
    assert_eq!(history.undo(&3), Some(0));
    Ok(())
}

#[test]
fn stable_boundary_is_compared_after_f32_cast() -> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(0.0, &0)?;
    history.feed_state(10.0, &1)?;
    history.feed_state(10.999_999_99, &1)?;
    assert_eq!(history.points.back(), Some(&1));
    assert!(!history.is_in_flux());
    assert!(history.has_undo(&1));
    Ok(())
}

#[test]
fn explicit_checkpoint_clears_flux() -> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(0.0, &0)?;
    history.feed_state(1.0, &1)?;
    assert!(history.is_in_flux());
    history.checkpoint(&2);
    assert!(!history.is_in_flux());
    Ok(())
}

#[test]
fn clone_does_not_require_state_default() {
    #[derive(Clone, PartialEq)]
    struct NoDefault(u8);

    let history = EditingTimeline::<NoDefault>::new();
    let cloned = history.clone();
    assert!(!cloned.is_in_flux());
}
