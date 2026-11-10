use super::{ObservedIsolatedHistoryError, ObservedStagedDocumentFrame};
use crate::{HistoryObservation, WorkspaceLeaseProvider};
use katana_language_editor_egui::{EguiTextCommandSurfaceEditor, KucRootBindingReceipt};
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame;

#[derive(Debug, thiserror::Error)]
pub enum CompleteRuntimeError {
    #[error("history frame observation is invalid or unavailable")]
    InvalidObservation,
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
        if effects.len() == 1
            && let Some(operation) = effects[0].isolated_history_operation()
            && editor
                .projection_provider()
                .has_observed_history()
                .map_err(|_| CompleteRuntimeError::Effect)?
        {
            Self::validate_observation(receipt, &observation)?;
            let effect = effects.remove(0);
            Self::restore_isolated_effect(observation, effect, operation, editor)?;
        } else if effects.len() == 1
            && effects[0].is_single_document_text_edit()
            && observation.snapshots().is_ok()
        {
            Self::validate_observation(receipt, &observation)?;
            effects
                .remove(0)
                .consume_observed(observation)
                .map_err(|_| CompleteRuntimeError::Effect)?;
        } else {
            Self::consume_fallback(std::mem::take(effects))?;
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
    ) -> Result<(), CompleteRuntimeError> {
        if !receipt.consumed_once() || observation.snapshots().is_err() {
            return Err(CompleteRuntimeError::InvalidObservation);
        }
        Ok(())
    }

    fn restore_isolated_effect(
        observation: HistoryObservation,
        effect: crate::PendingDocumentEffect,
        operation: katana_ui_core::text_surface::TextSurfaceHistoryOperation,
        editor: &mut EguiTextCommandSurfaceEditor<WorkspaceLeaseProvider>,
    ) -> Result<(), ObservedIsolatedHistoryError> {
        effect.restore_isolated_history(observation, operation, editor)
    }
}
