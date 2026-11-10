use super::{Body, HistoryBinding, HistoryTransitionError, ObservedDocumentHistory, Point, Proof};
use katana_language_editor::editing::{DocumentSnapshot, EditTransaction, EditingError};
use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;

#[derive(Debug)]
pub struct HistoryMovePlan {
    candidate: ObservedDocumentHistory,
    transaction: EditTransaction,
    result: DocumentSnapshot,
    ui_restore: Option<KucUiSelectionSnapshot>,
}

impl HistoryMovePlan {
    pub fn candidate(&self) -> &ObservedDocumentHistory {
        &self.candidate
    }
    pub fn transaction(&self) -> &EditTransaction {
        &self.transaction
    }
    pub fn result(&self) -> &DocumentSnapshot {
        &self.result
    }
    pub fn ui_restore(&self) -> Option<&KucUiSelectionSnapshot> {
        self.ui_restore.as_ref()
    }
    pub fn into_parts(
        self,
    ) -> (
        ObservedDocumentHistory,
        EditTransaction,
        DocumentSnapshot,
        Option<KucUiSelectionSnapshot>,
    ) {
        (
            self.candidate,
            self.transaction,
            self.result,
            self.ui_restore,
        )
    }
}

impl ObservedDocumentHistory {
    pub fn plan_undo(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<HistoryMovePlan, HistoryTransitionError> {
        self.plan(live, binding, false)
    }

    pub fn plan_redo(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
    ) -> Result<HistoryMovePlan, HistoryTransitionError> {
        self.plan(live, binding, true)
    }

    fn plan(
        &self,
        live: &DocumentSnapshot,
        binding: HistoryBinding,
        redo: bool,
    ) -> Result<HistoryMovePlan, HistoryTransitionError> {
        self.validate(live, binding)?;
        let current = self.checked_current(live)?;
        let mut candidate = self.clone();
        let target = if redo {
            candidate.timeline.redo(current)
        } else {
            candidate.timeline.undo(current)
        }
        .ok_or(EditingError::EmptyHistory)?;
        let body = restore_body(current, &target, live, redo)?;
        let mut target = adjust_target(&mut candidate, target, body)?;
        if redo && matches!(current.proof, Proof::Observed(_)) {
            /* WHY: 観測後のRedoは、その直前の実選択を次のUndoへ残す。 */
            target.arrival_before = Some(current.body.clone());
            candidate.replace_point(&target);
        }
        build_plan(candidate, target, live)
    }
}

fn build_plan(
    mut candidate: ObservedDocumentHistory,
    target: Point,
    live: &DocumentSnapshot,
) -> Result<HistoryMovePlan, HistoryTransitionError> {
    let transaction = EditTransaction::new(live, target.body.text(), target.body.selection())?;
    let result = transaction.apply(live)?;
    let ui_restore = match &target.proof {
        Proof::Direct => None,
        Proof::Observed(ui) => Some(ui.clone()),
        Proof::Unobserved => return Err(HistoryTransitionError::MissingObservation),
    };
    candidate.current = Some(target);
    candidate.pending = None;
    candidate.expected_revision = result.revision();
    Ok(HistoryMovePlan {
        candidate,
        transaction,
        result,
        ui_restore,
    })
}

fn restore_body(
    current: &Point,
    target: &Point,
    live: &DocumentSnapshot,
    redo: bool,
) -> Result<Body, HistoryTransitionError> {
    if redo {
        if target
            .arrival_before
            .as_ref()
            .is_some_and(|before| before.text() != live.text())
        {
            return Err(EditingError::PreimageMismatch.into());
        }
        Ok(target.body.clone())
    } else {
        Ok(match &current.arrival_before {
            Some(before) => before.clone(),
            None => target.body.clone(),
        })
    }
}

fn adjust_target(
    candidate: &mut ObservedDocumentHistory,
    mut target: Point,
    body: Body,
) -> Result<Point, HistoryTransitionError> {
    if target.body == body {
        return Ok(target);
    }
    if matches!(target.proof, Proof::Observed(_)) {
        return Err(HistoryTransitionError::ObservedTargetMismatch);
    }
    target.body = body;
    candidate.replace_point(&target);
    Ok(target)
}
