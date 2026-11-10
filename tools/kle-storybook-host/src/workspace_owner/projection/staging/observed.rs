use super::{Cancellation, PendingDocumentEffect, PendingInput};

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

    pub(crate) fn isolated_history_operation(
        &self,
    ) -> Option<katana_ui_core::text_surface::TextSurfaceHistoryOperation> {
        match self.input.as_ref()? {
            PendingInput::Document(batch) => batch.isolated_history_operation(),
            PendingInput::Combined(_, _) => None,
        }
    }

    pub(crate) fn reject_staged(self) {
        self.cancellation.reject();
    }

    pub(crate) fn restore_isolated_history(
        mut self,
        observation: crate::HistoryObservation,
        operation: katana_ui_core::text_surface::TextSurfaceHistoryOperation,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            super::super::WorkspaceLeaseProvider,
        >,
    ) -> Result<(), crate::ObservedIsolatedHistoryError> {
        let input = self
            .input
            .take()
            .ok_or(crate::ObservedIsolatedHistoryError::Closed)?;
        Self::validate_isolated_input(input, operation, &self.cancellation)?;
        let delivery = self
            .cancellation
            .claim_isolated_history()
            .map_err(|_| crate::ObservedIsolatedHistoryError::Closed)?;
        let outcome = self.cancellation.scope.restore_isolated_history(
            self.revision,
            observation,
            operation,
            editor,
        );
        let result = Self::history_restore_result(&outcome);
        if let Some(delivery) = delivery.filter(|_| result.is_err()) {
            delivery.reject();
        }
        self.cancellation.scope.record_outcome(outcome);
        result
    }

    fn validate_isolated_input(
        input: PendingInput,
        operation: katana_ui_core::text_surface::TextSurfaceHistoryOperation,
        cancellation: &Cancellation,
    ) -> Result<(), crate::ObservedIsolatedHistoryError> {
        let PendingInput::Document(batch) = input else {
            cancellation.reject();
            return Err(crate::ObservedIsolatedHistoryError::MixedEffect);
        };
        if batch.isolated_history_operation() != Some(operation) {
            cancellation.reject();
            return Err(crate::ObservedIsolatedHistoryError::NotIsolatedHistory);
        }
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
}
