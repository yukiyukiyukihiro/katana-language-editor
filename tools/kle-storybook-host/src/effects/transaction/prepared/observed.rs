use super::{EventBatch, HostEffectApplier, HostError, State};
use crate::{HistoryInputDocument, HistoryObservation, history_input::HistoryObservationFeeder};

pub(super) fn apply(
    next: &mut State,
    current: &State,
    batch: EventBatch,
    observation: Option<HistoryObservation>,
) -> Result<(), HostError> {
    let Some(observation) = observation else {
        return HostEffectApplier::apply_events(next, current, batch);
    };
    let (before, after) = observation.snapshots()?;
    if next.history_input_document.is_some() {
        return Err(HostError::PendingHistoryInput);
    }
    HistoryObservationFeeder::feed(next, observation.time, observation.binding, before, None)?;
    next.history_input_document = Some(HistoryInputDocument::presented(next.snapshot.clone()));
    HostEffectApplier::apply_events(next, current, batch)?;
    next.check_history_restore()?;
    let raw = next
        .history_input_document
        .take()
        .ok_or(HostError::InvalidHistoryObservation)?;
    HistoryObservationFeeder::feed(
        next,
        observation.time,
        observation.binding,
        after,
        Some(&raw),
    )
}
