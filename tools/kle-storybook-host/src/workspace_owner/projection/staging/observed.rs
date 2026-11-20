use super::{PendingDocumentEffect, PendingInput};
use crate::{HistoryObservation, history_input::HistoryRestoreInput};
use katana_ui_core::text_surface::TextSurfaceHistoryOperation;

mod classification;

#[derive(Debug, thiserror::Error)]
pub enum ObservedDocumentEffectError {
    #[error("staged effect is closed")]
    Closed,
    #[error("combined dialog effects cannot be consumed as an observed document batch")]
    CombinedEffect,
    #[error("history frame observation is invalid or unavailable")]
    InvalidObservation,
    #[error("observed document effect was rejected: {0:?}")]
    Rejected(super::super::WorkspaceRejection),
    #[error("observed document effect encountered an operation rejection")]
    OperationRejected,
    #[error("observed document effect failed; details are in the effect log")]
    Fault,
}

impl PendingDocumentEffect {
    pub(crate) fn is_single_document_text_edit(&self) -> bool {
        use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceEvent};

        let Some(PendingInput::Document(batch)) = self.input.as_ref() else {
            return false;
        };
        if !batch.toolbar.is_empty() || !batch.search.is_empty() {
            return false;
        }
        let mut changed = false;
        let mut selected = false;
        for event in &batch.text {
            match event {
                TextSurfaceEvent::TextArea(TextAreaEvent::Change(_)) if !changed => changed = true,
                TextSurfaceEvent::SelectionChanged { .. } => selected |= changed,
                event if crate::text_lifecycle::TextLifecycle::is_notification(event) => {}
                _ => return false,
            }
        }
        changed && selected
    }

    pub(crate) fn is_selection_only_document_effect(&self) -> bool {
        let Some(PendingInput::Document(batch)) = self.input.as_ref() else {
            return false;
        };
        classification::is_selection_only_batch(batch)
    }

    pub(crate) fn is_notification_only_document_effect(&self) -> bool {
        classification::is_notification_only_input(self.input.as_ref())
    }

    pub(crate) fn isolated_history_operation(
        &self,
    ) -> Option<katana_ui_core::text_surface::TextSurfaceHistoryOperation> {
        match self.input.as_ref()? {
            PendingInput::Document(batch) => batch.isolated_history_operation(),
            PendingInput::Combined(_, _) => None,
        }
    }

    pub(crate) fn is_terminal_undo(&self) -> bool {
        matches!(&self.input, Some(PendingInput::Document(batch)) if batch.terminal_undo_index().is_some())
    }

    pub(crate) fn reject_staged(self) {
        self.cancellation.reject();
    }

    pub(crate) fn restore_isolated_history(
        self,
        observation: HistoryObservation,
        operation: TextSurfaceHistoryOperation,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            super::super::WorkspaceLeaseProvider,
        >,
    ) -> Result<(), crate::ObservedIsolatedHistoryError> {
        self.restore_history(observation, editor, |batch, observation| {
            (batch.isolated_history_operation() == Some(operation))
                .then_some(HistoryRestoreInput::bound_isolated(operation, observation))
        })
    }

    pub(crate) fn reject_unbound_terminal(self) -> Result<(), crate::ObservedIsolatedHistoryError> {
        let reason = crate::WorkspaceRejection::UnboundHistoryRoot;
        self.reject_history(crate::WorkspaceEffectOutcome::Rejected(reason))?;
        Err(crate::ObservedIsolatedHistoryError::Rejected(reason))
    }

    fn restore_history(
        mut self,
        observation: HistoryObservation,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            super::super::WorkspaceLeaseProvider,
        >,
        prepare: impl FnOnce(
            crate::event_batch::EventBatch,
            HistoryObservation,
        ) -> Option<HistoryRestoreInput>,
    ) -> Result<(), crate::ObservedIsolatedHistoryError> {
        let input = self
            .input
            .take()
            .ok_or(crate::ObservedIsolatedHistoryError::Closed)?;
        let PendingInput::Document(batch) = input else {
            self.cancellation.reject();
            return Err(crate::ObservedIsolatedHistoryError::MixedEffect);
        };
        let binding = observation.binding;
        let Some(input) = prepare(batch, observation) else {
            self.cancellation.reject();
            return Err(crate::ObservedIsolatedHistoryError::NotIsolatedHistory);
        };
        self.execute_history_restore(binding, input, editor)
    }

    fn execute_history_restore(
        &self,
        binding: crate::HistoryBinding,
        input: HistoryRestoreInput,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            super::super::WorkspaceLeaseProvider,
        >,
    ) -> Result<(), crate::ObservedIsolatedHistoryError> {
        let delivery = self
            .cancellation
            .claim_history()
            .map_err(|_| crate::ObservedIsolatedHistoryError::Closed)?;
        let outcome =
            self.cancellation
                .scope
                .restore_history(self.revision, binding, input, editor);
        let result = Self::history_restore_result(&outcome);
        if let Some(delivery) = delivery.filter(|_| result.is_err()) {
            delivery.reject();
        }
        self.cancellation.scope.record_outcome(outcome);
        result
    }

    fn reject_history(
        &self,
        outcome: crate::WorkspaceEffectOutcome,
    ) -> Result<(), crate::ObservedIsolatedHistoryError> {
        if let Some(delivery) = self
            .cancellation
            .claim_history()
            .map_err(|_| crate::ObservedIsolatedHistoryError::Closed)?
        {
            delivery.reject();
        }
        self.cancellation.scope.record_outcome(outcome);
        Ok(())
    }

    fn history_restore_result(
        outcome: &crate::WorkspaceEffectOutcome,
    ) -> Result<(), crate::ObservedIsolatedHistoryError> {
        match outcome {
            crate::WorkspaceEffectOutcome::Applied => Ok(()),
            crate::WorkspaceEffectOutcome::Rejected(reason) => {
                Err(crate::ObservedIsolatedHistoryError::Rejected(*reason))
            }
            crate::WorkspaceEffectOutcome::Fault(error) => Err(
                crate::ObservedIsolatedHistoryError::Fault(error.to_string()),
            ),
            crate::WorkspaceEffectOutcome::OperationRejected(error) => Err(
                crate::ObservedIsolatedHistoryError::OperationRejected(error.to_string()),
            ),
        }
    }

    pub(crate) fn consume_observed(
        mut self,
        observation: crate::HistoryObservation,
    ) -> Result<(), ObservedDocumentEffectError> {
        let input = self
            .input
            .take()
            .ok_or(ObservedDocumentEffectError::Closed)?;
        self.cancellation
            .consume_observed(self.revision, input, observation)
    }

    pub(crate) fn consume_notification_idle(
        mut self,
        observation: crate::HistoryObservation,
    ) -> Result<(), ObservedDocumentEffectError> {
        let input = self
            .input
            .take()
            .ok_or(ObservedDocumentEffectError::Closed)?;
        self.cancellation
            .consume_notification_idle(self.revision, input, observation)
    }
}
