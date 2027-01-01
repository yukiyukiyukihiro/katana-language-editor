use super::{EventBatch, HostEffectApplier, HostError, State};
use crate::{
    HistoryInputDocument, HistoryObservation, effects::ObservationMode,
    history_input::HistoryObservationFeeder,
};

pub(in crate::effects::transaction) fn apply(
    next: &mut State,
    current: &State,
    batch: EventBatch,
    observation: ObservationMode,
) -> Result<(), HostError> {
    match observation {
        ObservationMode::NoObservation => HostEffectApplier::apply_events(next, current, batch),
        ObservationMode::CompletePair(observation) => {
            complete_pair(next, current, batch, observation)
        }
        ObservationMode::NotificationIdle(observation, _) => {
            notification_idle(next, current, batch, observation)
        }
    }
}

fn complete_pair(
    next: &mut State,
    current: &State,
    batch: EventBatch,
    observation: HistoryObservation,
) -> Result<(), HostError> {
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

fn notification_idle(
    next: &mut State,
    current: &State,
    batch: EventBatch,
    observation: HistoryObservation,
) -> Result<(), HostError> {
    let (before, after) = observation.idle_snapshots()?;
    if !next.snapshot.is_read_only() && (before.is_some() || after.is_some()) {
        HistoryObservationFeeder::idle(next, observation)?;
    }
    HostEffectApplier::apply_events(next, current, batch)
}
