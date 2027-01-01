use super::super::{EditingTimeline, HistoryTimeError};

const CHANGE_TIME: f64 = 0.1;
const EARLIER_TIME: f64 = 0.05;
const STABLE_TIME: f64 = 1.1;
const CAPACITY_INPUTS: usize = 105;
const OLDEST_RETAINED: usize = 5;

#[test]
fn state_mapping_preserves_flux_and_clock() -> Result<(), HistoryTimeError> {
    let mut history = EditingTimeline::new();
    history.feed_state(0.0, &0)?;
    history.feed_state(CHANGE_TIME, &1)?;
    let mut mapped = history.map_states(|value| value.to_string());
    assert!(mapped.is_in_flux());
    assert_eq!(
        mapped.feed_state(EARLIER_TIME, &"1".to_owned()),
        Err(HistoryTimeError::TimeWentBackwards)
    );
    mapped.feed_state(STABLE_TIME, &"1".to_owned())?;
    assert!(!mapped.is_in_flux());
    assert_eq!(mapped.undo(&"1".to_owned()), Some("0".to_owned()));
    Ok(())
}

#[test]
fn state_mapping_preserves_redo_order() {
    let mut history = EditingTimeline::new();
    for value in 0..4 {
        history.checkpoint(&value);
    }
    assert_eq!(history.undo(&3), Some(2));
    assert_eq!(history.undo(&2), Some(1));
    let mut mapped = history.map_states(|value| value.to_string());
    assert_eq!(mapped.redo(&"1".to_owned()), Some("2".to_owned()));
    assert_eq!(mapped.redo(&"2".to_owned()), Some("3".to_owned()));
}

#[test]
fn state_mapping_preserves_capacity_and_order() -> Result<(), &'static str> {
    let mut history = EditingTimeline::new();
    for value in 0..CAPACITY_INPUTS {
        history.checkpoint(&value);
    }
    let mut mapped = history.map_states(|value| value.to_string());
    let mut current = (CAPACITY_INPUTS - 1).to_string();
    for expected in (OLDEST_RETAINED..CAPACITY_INPUTS - 1).rev() {
        current = mapped.undo(&current).ok_or("retained point missing")?;
        assert_eq!(current, expected.to_string());
    }
    assert_eq!(mapped.undo(&current), None);
    Ok(())
}

#[test]
fn state_mapping_does_not_require_clone_for_intermediate_values() {
    struct Owned(String);
    let mut history = EditingTimeline::new();
    history.checkpoint(&"first".to_owned());
    history.checkpoint(&"second".to_owned());
    let owned = history.map_states(Owned);
    let mut restored = owned.map_states(|Owned(value)| value);
    assert_eq!(
        restored.undo(&"second".to_owned()),
        Some("first".to_owned())
    );
    assert_eq!(
        restored.redo(&"first".to_owned()),
        Some("second".to_owned())
    );
}

#[test]
fn newly_equal_states_keep_their_existing_positions() {
    let mut history = EditingTimeline::new();
    for value in 0..3 {
        history.checkpoint(&value);
    }
    let mut mapped = history.map_states(|_| false);
    assert_eq!(mapped.undo_len(&false), 2);
    assert_eq!(mapped.undo(&false), Some(false));
    assert_eq!(mapped.undo(&false), Some(false));
    assert_eq!(mapped.undo(&false), None);
    assert_eq!(mapped.redo_len(&false), 2);
    assert_eq!(mapped.redo(&false), Some(false));
    assert_eq!(mapped.redo(&false), Some(false));
    assert_eq!(mapped.redo(&false), None);
}
