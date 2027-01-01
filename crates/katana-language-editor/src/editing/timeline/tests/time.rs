use super::super::{EditingTimeline, HistoryTimeError};

#[test]
fn invalid_times_are_rejected_with_typed_errors() {
    for time in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut history = EditingTimeline::new();
        let before = history.clone();
        assert_eq!(
            history.feed_state(time, &1),
            Err(HistoryTimeError::InvalidTime)
        );
        assert!(!history.is_in_flux());
        assert!(!history.has_undo(&1));
        assert_unchanged(&history, &before);
    }
}

#[test]
fn backward_time_is_rejected_but_equal_time_is_allowed() -> Result<(), HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(1.0, &1)?;
    assert_eq!(
        history.feed_state(0.9, &2),
        Err(HistoryTimeError::TimeWentBackwards)
    );
    history.feed_state(1.0, &2)?;
    assert!(history.is_in_flux());
    Ok(())
}

#[test]
fn rejected_feed_is_atomic_and_last_valid_time_is_retained() -> Result<(), HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(5.0, &1)?;
    history.feed_state(6.0, &2)?;
    let before = history.clone();
    assert_eq!(
        history.feed_state(f64::NAN, &3),
        Err(HistoryTimeError::InvalidTime)
    );
    assert_unchanged(&history, &before);
    assert_eq!(
        history.feed_state(5.5, &3),
        Err(HistoryTimeError::TimeWentBackwards)
    );
    assert_unchanged(&history, &before);
    assert!(history.is_in_flux());
    history.feed_state(6.0, &2)?;
    assert!(history.is_in_flux());
    assert_eq!(history.undo(&2), Some(1));
    Ok(())
}

fn assert_unchanged(actual: &EditingTimeline<i32>, expected: &EditingTimeline<i32>) {
    assert_eq!(actual.points, expected.points);
    assert_eq!(actual.redos, expected.redos);
    assert_eq!(actual.last_time, expected.last_time);
    let flux = |history: &EditingTimeline<i32>| {
        history
            .flux
            .as_ref()
            .map(|flux| (flux.start_time, flux.latest_change_time, flux.latest_state))
    };
    assert_eq!(flux(actual), flux(expected));
}

#[test]
fn every_invalid_feed_preserves_pending_flux_and_accepts_retry() -> Result<(), HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(5.0, &1)?;
    history.feed_state(6.0, &2)?;
    let before = history.clone();
    for time in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 5.5] {
        assert!(history.feed_state(time, &3).is_err());
        assert_unchanged(&history, &before);
    }
    history.feed_state(6.0, &2)?;
    history.feed_state(7.0, &2)?;
    assert_eq!(history.points.back(), Some(&2));
    assert!(!history.is_in_flux());
    Ok(())
}

#[test]
fn rejected_feed_preserves_redo_and_accepts_retry_at_same_time() -> Result<(), HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(0.0, &1)?;
    history.checkpoint(&2);
    assert_eq!(history.undo(&2), Some(1));
    assert_eq!(
        history.feed_state(-1.0, &1),
        Err(HistoryTimeError::InvalidTime)
    );
    assert!(history.has_redo(&1));
    history.feed_state(0.0, &1)?;
    assert!(history.has_redo(&1));
    Ok(())
}
