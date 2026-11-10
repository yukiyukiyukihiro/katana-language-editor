use super::{Body, HistoryBinding, HistoryTransitionError, ObservedDocumentHistory, Point, Proof};
use crate::HistoryInputDocument;
use katana_language_editor::editing::{DocumentSnapshot, EditTransaction, EditingError};
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;

impl ObservedDocumentHistory {
    pub(crate) fn binding(&self) -> HistoryBinding {
        self.binding
    }

    /* WHY: 未観測の選択を保存せず、coreのcounts計算にだけ渡す。 */
    pub(crate) fn counts(&self) -> (usize, usize) {
        let transient = self.pending.as_ref().map(|body| Point {
            body: body.clone(),
            proof: Proof::Unobserved,
            arrival_before: None,
            identity: 0,
        });
        let current = transient.as_ref().or(self.current.as_ref());
        current.map_or((0, 0), |point| {
            (self.timeline.undo_len(point), self.timeline.redo_len(point))
        })
    }

    pub fn apply(
        &mut self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
        transaction: EditTransaction,
    ) -> Result<DocumentSnapshot, HistoryTransitionError> {
        self.validate(live, binding)?;
        let result = transaction.apply(live)?;
        if result != *live {
            self.pending = Some(Body::from_snapshot(&result));
        }
        self.expected_revision = result.revision();
        Ok(result)
    }

    pub(crate) fn move_selection(&mut self, live: &DocumentSnapshot, result: &DocumentSnapshot) {
        if live.selection() != result.selection() {
            self.pending = Some(Body::from_snapshot(result));
        }
    }

    pub fn observe_before(
        &mut self,
        time: f64,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
    ) -> Result<(), HistoryTransitionError> {
        self.observe(time, Body::from_snapshot(live), live, binding, ui)
    }

    pub fn observe_after(
        &mut self,
        time: f64,
        raw: &HistoryInputDocument,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
    ) -> Result<(), HistoryTransitionError> {
        let body = Body::from_input(raw);
        self.observe(time, body, live, binding, ui)
    }

    fn observe(
        &mut self,
        time: f64,
        body: Body,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
        ui: KucUiSelectionSnapshot,
    ) -> Result<(), HistoryTransitionError> {
        self.validate(live, binding)?;
        body.selection().validate(body.text())?;
        let mut candidate = self.clone();
        let point = candidate.observed_point(body, ui)?;
        candidate.timeline.feed_state(time, &point)?;
        candidate.pending = if point.body.matches(live) {
            None
        } else {
            Some(Body::from_snapshot(live))
        };
        candidate.current = Some(point);
        candidate.expected_revision = live.revision();
        *self = candidate;
        Ok(())
    }

    fn observed_point(
        &mut self,
        body: Body,
        ui: KucUiSelectionSnapshot,
    ) -> Result<Point, HistoryTransitionError> {
        let mut point = Point {
            body,
            proof: Proof::Observed(ui),
            arrival_before: None,
            identity: 0,
        };
        if let Some(current) = self.current.as_ref().filter(|current| **current == point) {
            point = current.clone();
        } else if let Some(current) = self
            .current
            .as_ref()
            .filter(|current| matches!(current.proof, Proof::Direct) && current.body == point.body)
        {
            point.identity = current.identity;
            point.arrival_before = current.arrival_before.clone();
            self.replace_point(&point);
        } else {
            point.identity = self.allocate()?;
        }
        Ok(point)
    }

    pub fn checkpoint_external_before(
        &mut self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<(), HistoryTransitionError> {
        self.validate(live, binding)?;
        let point = self.checked_current(live)?.clone();
        if !point.body.matches(live) {
            return Err(EditingError::PreimageMismatch.into());
        }
        self.timeline.checkpoint(&point);
        Ok(())
    }
}
