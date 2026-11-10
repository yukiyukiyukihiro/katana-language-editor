use std::sync::Arc;

use super::super::EditingTimeline;

#[test]
fn point_capacity_is_one_hundred() {
    let mut history = EditingTimeline::new();
    for state in 0..105 {
        history.checkpoint(&state);
    }
    assert_eq!(history.points.len(), 100);
    assert_eq!(history.points.front(), Some(&5));
    let mut current = 104;
    for _ in 0..99 {
        let previous = current - 1;
        assert_eq!(history.undo(&current), Some(previous));
        current = previous;
    }
    assert!(!history.has_undo(&5));
}

#[test]
fn cloned_timeline_shares_arc_payload() {
    let payload = Arc::new(String::from("payload"));
    let mut history = EditingTimeline::new();
    history.checkpoint(&Arc::clone(&payload));
    let cloned = history.clone();
    let stored = history.points.back();
    let copied = cloned.points.back();
    assert!(matches!((stored, copied), (Some(left), Some(right)) if Arc::ptr_eq(left, right)));
}

#[test]
fn cloned_flux_shares_arc_payload() -> Result<(), super::super::HistoryTimeError> {
    let mut history = EditingTimeline::<Arc<str>>::new();
    history.feed_state(0.0, &Arc::from("before"))?;
    history.feed_state(0.0, &Arc::from("after"))?;
    let cloned = history.clone();
    let stored = history.flux.as_ref().map(|flux| &flux.latest_state);
    let copied = cloned.flux.as_ref().map(|flux| &flux.latest_state);
    assert!(matches!((stored, copied), (Some(left), Some(right)) if Arc::ptr_eq(left, right)));
    Ok(())
}

#[test]
fn cloned_redo_shares_arc_payload() {
    let mut history = EditingTimeline::new();
    let before: Arc<str> = Arc::from("before");
    let after: Arc<str> = Arc::from("after");
    history.checkpoint(&before);
    history.checkpoint(&after);
    assert_eq!(history.undo(&after), Some(before));
    let cloned = history.clone();
    let stored = history.redos.last();
    let copied = cloned.redos.last();
    assert!(matches!((stored, copied), (Some(left), Some(right)) if Arc::ptr_eq(left, right)));
}

#[test]
fn debug_does_not_require_payload_debug() {
    #[derive(Clone, PartialEq)]
    struct Opaque;

    let mut history = EditingTimeline::new();
    history.checkpoint(&Opaque);
    assert!(format!("{history:?}").contains("point_count"));
}
