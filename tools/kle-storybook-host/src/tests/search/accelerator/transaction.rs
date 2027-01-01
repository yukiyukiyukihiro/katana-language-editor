use super::fixture::batch;
use super::{HostError, ToolbarEvent, dispatch, host, pair, plain};
use crate::{
    effects::HostEffectApplier, event_batch::EventBatch, host::State, projection::LeaseFactory,
};
use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceEvent};

#[test]
fn toggles_preserve_document_and_storage_invariants() -> Result<(), HostError> {
    let host = host()?;
    let before = host.state();
    assert!(before.dirty);
    assert_eq!((before.undo_len, before.redo_len), (1, 1));
    assert_eq!(
        (before.selection.anchor(), before.selection.focus()),
        (7, 0)
    );
    let shared = host.shared();
    let saved = shared.borrow().clone();
    for _ in 0..4 {
        dispatch(&host, pair(&host))?;
        assert_eq!(host.state(), before);
        assert_storage_equal(&shared.borrow(), &saved);
    }
    let mut expected = saved.clone();
    expected.redo()?;
    shared.borrow_mut().redo()?;
    assert_eq!(shared.borrow().snapshot(), expected.snapshot());
    expected.undo()?;
    shared.borrow_mut().undo()?;
    assert_eq!(shared.borrow().snapshot(), expected.snapshot());
    Ok(())
}

fn assert_storage_equal(actual: &State, expected: &State) {
    assert_eq!(actual.saved_revision, expected.saved_revision);
    assert_eq!(actual.pending_save_revision, expected.pending_save_revision);
    assert_eq!(
        actual.latest_projection_revision,
        expected.latest_projection_revision
    );
    assert_eq!(actual.storage.text(), expected.storage.text());
    assert_eq!(
        actual.storage.has_pending_save(),
        expected.storage.has_pending_save()
    );
    assert_eq!(
        actual.storage.document_path(),
        expected.storage.document_path()
    );
}

#[test]
fn unknown_command_rolls_back_toggle_and_search_navigation() -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let shared = host.shared();
    shared.borrow_mut().search_navigation.activate(&(4..7))?;
    let before = shared.borrow().clone();
    let document = host.state();
    let mut events = pair(&host);
    events.push(ToolbarEvent::CommandActivated {
        action_id: "unknown".into(),
    });
    let result = HostEffectApplier::apply_batch(
        &shared,
        document.revision,
        before.latest_projection_revision,
        editing_batch(events),
    );
    assert!(matches!(result, Err(HostError::UnsupportedEvent)));
    assert_unchanged(&shared.borrow(), &before);
    assert_eq!(host.state(), document);
    Ok(())
}

fn editing_batch(events: Vec<ToolbarEvent>) -> EventBatch {
    let mut batch = batch(events);
    batch.text = vec![
        TextSurfaceEvent::TextArea(TextAreaEvent::Change("cat changed".into())),
        TextSurfaceEvent::SelectionChanged {
            selection_start: 3,
            selection_end: 3,
        },
    ];
    batch
}

fn assert_unchanged(actual: &State, before: &State) {
    assert_eq!(actual.snapshot(), before.snapshot());
    assert_eq!(actual.search_visible, before.search_visible);
    assert_eq!(actual.search, before.search);
    assert_eq!(actual.search_results, before.search_results);
    assert_eq!(actual.active_match, before.active_match);
    assert_eq!(
        actual.search_navigation.pending(),
        before.search_navigation.pending()
    );
    assert_storage_equal(actual, before);
}

#[test]
fn stale_revision_and_projection_reject_before_toggle() -> Result<(), HostError> {
    let host = host()?;
    let shared = host.shared();
    let before = shared.borrow().clone();
    let revision = before.snapshot().revision();
    let projection = before.latest_projection_revision;
    let result =
        HostEffectApplier::apply_batch(&shared, revision + 1, projection, batch(pair(&host)));
    assert!(matches!(result, Err(HostError::StaleRevision { .. })));
    assert_unchanged(&shared.borrow(), &before);
    let result =
        HostEffectApplier::apply_batch(&shared, revision, projection + 1, batch(pair(&host)));
    assert!(matches!(result, Err(HostError::StaleProjection)));
    assert_unchanged(&shared.borrow(), &before);
    Ok(())
}

#[test]
fn real_pair_uses_existing_opaque_one_shot_effect() -> Result<(), HostError> {
    let host = host()?;
    let before = host.state();
    for visible in [true, false, true] {
        let shared = host.shared();
        let projection = shared.borrow().latest_projection_revision;
        let effect = LeaseFactory::batch_effect(
            shared,
            host.effect_error_slot(),
            before.revision,
            projection,
            batch(pair(&host)),
        );
        assert!(effect.consume_once().is_ok());
        assert_eq!(host.shared().borrow().search_visible, visible);
        assert_eq!(host.state(), before);
        assert_eq!(host.last_effect_error(), None);
    }
    Ok(())
}
