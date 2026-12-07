use super::{ObservedIsolatedHistoryError, ObservedStagedDocumentFrame};
use crate::{HistoryObservation, WorkspaceLeaseProvider};
use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, KucRootBindingReceipt};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;

#[derive(Debug, thiserror::Error)]
pub enum CompleteRuntimeError {
    #[error(transparent)]
    Projection(crate::WorkspaceProjectionError),
    #[error(transparent)]
    BoundRestore(crate::HistoryRestoreExecutionError),
    #[error("history frame observation is invalid or unavailable")]
    InvalidObservation,
    #[error("history frame observation is invalid or unavailable: {0}")]
    InvalidSelectionObservation(String),
    #[error("unexpected workspace global action event")]
    GlobalActionMismatch,
    #[error("workspace global action effect failed")]
    GlobalActionEffect,
    #[error("staged frame is closed")]
    Closed,
    #[error(transparent)]
    Restore(#[from] ObservedIsolatedHistoryError),
    #[error("one or more staged effects could not be consumed")]
    Effect,
}

impl ObservedStagedDocumentFrame {
    pub fn complete_runtime(
        self,
        editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ) -> Result<(EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt), CompleteRuntimeError>
    {
        let Self {
            staging,
            before,
            closed_kuc_opaque_frame,
            receipt,
            time,
            binding,
        } = self;
        let observation = HistoryObservation::new(
            time,
            binding,
            before,
            closed_kuc_opaque_frame.ui_selection_after_input().clone(),
        );
        let mut effects = staging.take().map_err(|_| CompleteRuntimeError::Closed)?;
        Self::consume_effects(&mut effects, &receipt, observation, editor)?;
        Ok((closed_kuc_opaque_frame, receipt))
    }

    fn consume_effects(
        effects: &mut Vec<crate::PendingDocumentEffect>,
        receipt: &KucRootBindingReceipt,
        observation: HistoryObservation,
        editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ) -> Result<(), CompleteRuntimeError> {
        if effects.len() != 1 {
            return Self::consume_fallback(std::mem::take(effects));
        }
        if effects[0].is_terminal_undo() {
            Self::validate_observation(receipt, &observation, false)?;
            return effects
                .remove(0)
                .reject_unbound_terminal()
                .map_err(Into::into);
        }
        Self::consume_single(effects.remove(0), receipt, observation, editor)
    }

    fn consume_single(
        effect: crate::PendingDocumentEffect,
        receipt: &KucRootBindingReceipt,
        observation: HistoryObservation,
        editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ) -> Result<(), CompleteRuntimeError> {
        if let Some(operation) = effect.isolated_history_operation()
            && editor
                .projection_provider()
                .has_observed_history()
                .map_err(|_| CompleteRuntimeError::Effect)?
        {
            Self::validate_observation(receipt, &observation, true)?;
            effect.restore_isolated_history(observation, operation, editor)?;
        } else if effect.is_single_document_text_edit() && observation.snapshots().is_ok() {
            Self::validate_observation(receipt, &observation, false)?;
            effect
                .consume_observed(observation)
                .map_err(|_| CompleteRuntimeError::Effect)?;
        } else {
            effect.consume().map_err(|_| CompleteRuntimeError::Effect)?;
        }
        Ok(())
    }

    fn consume_fallback(
        effects: Vec<crate::PendingDocumentEffect>,
    ) -> Result<(), CompleteRuntimeError> {
        let mut failed = false;
        for effect in effects {
            failed |= effect.consume().is_err();
        }
        if failed {
            return Err(CompleteRuntimeError::Effect);
        }
        Ok(())
    }

    fn validate_observation(
        receipt: &KucRootBindingReceipt,
        observation: &HistoryObservation,
        isolated: bool,
    ) -> Result<(), CompleteRuntimeError> {
        let valid = if isolated {
            observation.isolated_before().is_ok()
        } else {
            observation.snapshots().is_ok()
        };
        if !receipt.consumed_once() || !valid {
            return Err(CompleteRuntimeError::InvalidObservation);
        }
        Ok(())
    }
}
