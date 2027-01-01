use super::*;

pub(super) fn batch(text: Vec<TextSurfaceEvent>) -> EventBatch {
    EventBatch {
        text,
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}

pub(super) fn gutter(logical_row: usize) -> TextSurfaceEvent {
    TextSurfaceEvent::GutterRowActivated { logical_row }
}

pub(super) fn command(id: &str) -> CommandChromeToolbarEvent {
    CommandChromeToolbarEvent::CommandActivated {
        action_id: id.into(),
    }
}

pub(super) fn pending(
    host: &FunctionalEditorHost,
) -> Result<TextSurfaceScrollRequest, &'static str> {
    host.shared()
        .borrow()
        .search_navigation
        .pending()
        .ok_or("missing scroll request")
}

pub(super) fn apply(host: &FunctionalEditorHost, events: EventBatch) -> Result<(), HostError> {
    let shared = host.shared();
    let state = shared.borrow();
    let revision = state.snapshot.revision();
    let projection = state.latest_projection_revision;
    drop(state);
    HostEffectApplier::apply_batch(&shared, revision, projection, events)
}

pub(super) fn consume(host: &FunctionalEditorHost, events: EventBatch) -> TestResult {
    let shared = host.shared();
    let state = shared.borrow();
    let effect = LeaseFactory::batch_effect(
        host.shared(),
        host.effect_error_slot(),
        state.snapshot.revision(),
        state.latest_projection_revision,
        events,
    );
    drop(state);
    effect
        .consume_once()
        .map_err(|error| std::io::Error::other(format!("{error:?}")))?;
    Ok(())
}
