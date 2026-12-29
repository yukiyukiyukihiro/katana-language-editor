use super::{HistoryBinding, HostError, Request, Snapshot, TextSurfaceEvent};
use crate::{
    HistoryObservation,
    effects::HostEffectApplier,
    event_batch::EventBatch,
    history_input::{HistoryInputDocument, HistoryObservationFeeder, PreparedHistoryCandidate},
    host::State,
    search_navigation::delivery::JournalFork,
};
use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceHistoryOperation};

pub(crate) struct OrderedPlan {
    candidate: State,
    journal: JournalFork,
    binding: HistoryBinding,
    time: f64,
    before: Snapshot,
    last: Option<Request>,
    prefix: Vec<TextSurfaceEvent>,
    target: Snapshot,
}

impl OrderedPlan {
    pub(super) fn begin(
        live: &State,
        time: f64,
        binding: HistoryBinding,
        before: Snapshot,
    ) -> Result<Self, HostError> {
        live.check_history_restore()?;
        if live.history_input_document.is_some() {
            return Err(HostError::PendingHistoryInput);
        }
        let mut candidate = live.clone();
        let journal = candidate.search_navigation.fork_journal();
        HistoryObservationFeeder::feed(&mut candidate, time, binding, before.clone(), None)?;
        Ok(Self {
            candidate,
            journal,
            binding,
            time,
            before: before.clone(),
            last: None,
            prefix: Vec::new(),
            target: before,
        })
    }

    pub(super) fn preview(&self) -> &State {
        &self.candidate
    }

    pub(super) fn advance(
        &mut self,
        request: Request,
        events: &[TextSurfaceEvent],
        snapshot: &Snapshot,
    ) -> Result<Snapshot, HostError> {
        self.accept_delivery(request)?;
        let input = edits(events)?;
        self.prefix.extend_from_slice(&input);
        self.apply(input, snapshot)?;
        self.target = self.move_history(request.operation(), snapshot)?;
        self.candidate.refresh_search()?;
        Ok(self.target.clone())
    }

    fn accept_delivery(&mut self, request: Request) -> Result<(), HostError> {
        if let Some(last) = self.last {
            let delivery = request.delivery();
            if last.delivery().frame() != delivery.frame()
                || last.delivery().event_index() >= delivery.event_index()
            {
                return Err(HostError::InvalidHistoryObservation);
            }
        }
        self.last = Some(request);
        Ok(())
    }

    fn move_history(
        &mut self,
        operation: TextSurfaceHistoryOperation,
        snapshot: &Snapshot,
    ) -> Result<Snapshot, HostError> {
        let result = match operation {
            TextSurfaceHistoryOperation::Undo => self.candidate.undo(),
            TextSurfaceHistoryOperation::Redo => self.candidate.redo(),
        };
        match result {
            Err(HostError::PendingHistoryRestore) => self
                .candidate
                .pending_history_restore
                .take()
                .ok_or(HostError::InvalidHistoryObservation),
            Ok(()) => Ok(snapshot.clone()),
            Err(error) => Err(error),
        }
    }

    fn apply(
        &mut self,
        events: Vec<TextSurfaceEvent>,
        snapshot: &Snapshot,
    ) -> Result<(), HostError> {
        let raw =
            HistoryInputDocument::presented(self.candidate.snapshot.clone()).observe(&events)?;
        HostEffectApplier::apply_texts(&mut self.candidate, events)?;
        HistoryObservationFeeder::feed(
            &mut self.candidate,
            self.time,
            self.binding,
            snapshot.clone(),
            Some(&raw),
        )
    }

    pub(crate) fn finish(
        mut self,
        batch: EventBatch,
        observation: HistoryObservation,
    ) -> Result<PreparedHistoryCandidate, HostError> {
        let (before, after) = observation.snapshots()?;
        if self.binding != observation.binding
            || self.time.to_bits() != observation.time.to_bits()
            || before != self.before
            || !batch.toolbar.is_empty()
            || !batch.search.is_empty()
        {
            return Err(HostError::InvalidHistoryObservation);
        }
        /* WHY: 操作前の変更は通常の通知にも含まれる。完全一致した部分だけを一度消費する。 */
        let all = edits(&batch.text)?;
        let suffix = all
            .strip_prefix(self.prefix.as_slice())
            .ok_or(HostError::InvalidHistoryObservation)?;
        if suffix.is_empty() && self.target != after {
            return Err(HostError::InvalidHistoryObservation);
        }
        self.apply(suffix.to_vec(), &after)?;
        let navigation = batch.text.into_iter().filter(is_scroll).collect();
        HostEffectApplier::apply_texts(&mut self.candidate, navigation)?;
        PreparedHistoryCandidate::seal(self.candidate, after, self.journal)
    }
}

fn is_scroll(event: &TextSurfaceEvent) -> bool {
    matches!(
        event,
        TextSurfaceEvent::ScrollRequestAcknowledged(_)
            | TextSurfaceEvent::ScrollRequestRejected { .. }
    )
}

fn edits(events: &[TextSurfaceEvent]) -> Result<Vec<TextSurfaceEvent>, HostError> {
    let mut accepted = Vec::new();
    for event in events {
        match event {
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(_))
            | TextSurfaceEvent::SelectionChanged { .. } => accepted.push(event.clone()),
            _ if is_scroll(event)
                || crate::text_lifecycle::TextLifecycle::is_notification(event) => {}
            _ => return Err(HostError::MixedEditAndHistory),
        }
    }
    Ok(accepted)
}
