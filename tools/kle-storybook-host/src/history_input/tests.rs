use super::*;
use crate::{FunctionalEditorHost, effects::HostEffectApplier, event_batch::EventBatch};
use katana_ui_core::molecule::command_chrome::CommandChromeToolbarEvent;
use katana_ui_core::text_surface::TextSurfaceHistoryOperation;

mod atomic;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn selection_only_observation_shares_body_and_preserves_direction() -> TestResult {
    let snapshot = DocumentSnapshot::new("日⭐️", ByteSelection::new(0, 0), 1, true)?;
    let input = HistoryInputDocument::presented(snapshot);
    let selected = input.observe(&[selection(input.text().len(), 0)])?;
    assert!(std::ptr::eq(input.text(), selected.text()));
    assert_eq!(
        selected.selection(),
        ByteSelection::new(input.text().len(), 0)
    );
    assert_eq!(input.selection(), ByteSelection::new(0, 0));
    Ok(())
}

#[test]
fn changed_notice_requires_selection_after_last_change() -> TestResult {
    let input = HistoryInputDocument::presented(DocumentSnapshot::new(
        "before",
        ByteSelection::new(0, 0),
        1,
        false,
    )?);
    let changed = TextSurfaceEvent::TextArea(TextAreaEvent::Change("入力⭐️".into()));
    for events in [vec![changed.clone()], vec![selection(0, 0), changed]] {
        assert!(matches!(
            input.observe(&events),
            Err(HostError::MissingFinalSelection)
        ));
    }
    assert_eq!(input.text(), "before");
    Ok(())
}

#[test]
fn invalid_unicode_selection_is_rejected_without_clamping() -> TestResult {
    let input = HistoryInputDocument::presented(DocumentSnapshot::new(
        "日⭐️",
        ByteSelection::new(0, 0),
        1,
        false,
    )?);
    assert!(matches!(
        input.observe(&[selection(1, 1)]),
        Err(HostError::Editing(_))
    ));
    assert_eq!(input.selection(), ByteSelection::new(0, 0));
    Ok(())
}

#[test]
fn toolbar_host_effect_does_not_replace_input_surface_body() -> TestResult {
    let host = FunctionalEditorHost::with_document("before", false)?;
    host.begin_history_input_document()?;
    let batch = EventBatch {
        text: Vec::new(),
        search: Vec::new(),
        toolbar: vec![CommandChromeToolbarEvent::CommandActivated {
            action_id: "heading1".into(),
        }],
    };
    HostEffectApplier::apply_batch(&host.shared(), host.state().revision, 0, batch)?;
    let observed = host
        .take_history_input_document()?
        .ok_or("input observation missing")?;
    assert_eq!(host.state().text, "# before");
    assert_eq!(observed.text(), "before");
    Ok(())
}

#[test]
fn failed_batch_does_not_publish_partial_observation_or_document() -> TestResult {
    let host = FunctionalEditorHost::with_document("before", false)?;
    host.begin_history_input_document()?;
    let before = host.state();
    let batch = EventBatch {
        text: vec![TextSurfaceEvent::TextArea(TextAreaEvent::Change(
            "broken".into(),
        ))],
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    assert!(matches!(
        HostEffectApplier::apply_batch(&host.shared(), before.revision, 0, batch),
        Err(HostError::MissingFinalSelection)
    ));
    assert_eq!(host.state(), before);
    assert_eq!(
        host.take_history_input_document()?
            .ok_or("input observation missing")?
            .text(),
        "before"
    );
    Ok(())
}

#[test]
fn capture_requires_explicit_consumption_before_next_begin() -> TestResult {
    let host = FunctionalEditorHost::with_document("before", false)?;
    host.begin_history_input_document()?;
    assert!(matches!(
        host.begin_history_input_document(),
        Err(HostError::PendingHistoryInput)
    ));
    assert!(host.take_history_input_document()?.is_some());
    assert!(host.take_history_input_document()?.is_none());
    host.begin_history_input_document()?;
    assert!(host.take_history_input_document()?.is_some());
    Ok(())
}

#[test]
fn input_notice_body_survives_host_undo_in_same_batch() -> TestResult {
    let host = FunctionalEditorHost::with_document("before", false)?;
    host.begin_history_input_document()?;
    let text = "入力⭐️";
    let batch = EventBatch {
        text: vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(text.into())),
            selection(text.len(), text.len()),
            TextSurfaceEvent::HistoryRequested(TextSurfaceHistoryOperation::Undo),
        ],
        toolbar: Vec::new(),
        search: Vec::new(),
    };
    HostEffectApplier::apply_batch(&host.shared(), host.state().revision, 0, batch)?;
    let observed = host
        .take_history_input_document()?
        .ok_or("input observation missing")?;
    assert_eq!(observed.text(), text);
    assert_eq!(
        observed.selection(),
        ByteSelection::new(text.len(), text.len())
    );
    assert_eq!(host.state().text, "before");
    assert_eq!((host.state().undo_len, host.state().redo_len), (0, 1));
    Ok(())
}

#[test]
fn observed_changed_body_is_shared_across_selection_only_notices() -> TestResult {
    let initial = HistoryInputDocument::presented(DocumentSnapshot::new(
        "before",
        ByteSelection::new(0, 0),
        1,
        false,
    )?);
    let text = "入力⭐️";
    let changed = initial.observe(&[
        TextSurfaceEvent::TextArea(TextAreaEvent::Change(text.into())),
        selection(text.len(), text.len()),
    ])?;
    let moved = changed.observe(&[selection(text.len(), 0)])?;
    assert!(std::ptr::eq(changed.text(), moved.text()));
    assert_eq!(moved.selection(), ByteSelection::new(text.len(), 0));
    assert_eq!(initial.text(), "before");
    Ok(())
}

#[test]
fn borrow_conflict_preserves_unconsumed_capture() -> TestResult {
    let host = FunctionalEditorHost::with_document("before", false)?;
    host.begin_history_input_document()?;
    let shared = host.shared();
    let guard = shared.borrow_mut();
    assert!(matches!(
        host.begin_history_input_document(),
        Err(HostError::StateBorrowConflict)
    ));
    assert!(matches!(
        host.take_history_input_document(),
        Err(HostError::StateBorrowConflict)
    ));
    drop(guard);
    let captured = host
        .take_history_input_document()?
        .ok_or("capture missing")?;
    assert_eq!(captured.text(), "before");
    Ok(())
}

fn selection(anchor: usize, focus: usize) -> TextSurfaceEvent {
    TextSurfaceEvent::SelectionChanged {
        selection_start: anchor,
        selection_end: focus,
    }
}
