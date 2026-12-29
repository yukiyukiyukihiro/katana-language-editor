use super::{BoundObservedRuntime, ForwardedObservedKucFrame, PendingDocumentEffect};
use crate::{CompleteRuntimeError, HistoryObservation, WorkspaceProjectionError};
use katana_language_editor_egui::KucRootBindingReceipt;
use katana_ui_core::egui::text_command_surface::KucGlobalActionEvent;

impl BoundObservedRuntime<'_> {
    pub fn receipt(&self) -> &KucRootBindingReceipt {
        self.port.receipt()
    }

    pub fn complete(self) -> Result<ForwardedObservedKucFrame, CompleteRuntimeError> {
        self.complete_with_global_actions(&[])
    }

    pub fn complete_with_global_actions(
        mut self,
        events: &[KucGlobalActionEvent],
    ) -> Result<ForwardedObservedKucFrame, CompleteRuntimeError> {
        self.source
            .validate()
            .map_err(CompleteRuntimeError::Projection)?;
        if !self.port.receipt().consumed_once() {
            return Err(CompleteRuntimeError::InvalidObservation);
        }
        let global_effect = self.global_search.claim(&self.source.provider, events)?;
        if let Some(plan) = self.ordered.take().map_err(super::ordered::failure)? {
            if global_effect.is_some() {
                return Err(CompleteRuntimeError::GlobalActionMismatch);
            }
            self.complete_ordered(plan)?;
        } else if let Some(effect) = self.effect.take() {
            self.complete_effect(effect)?;
        } else {
            self.complete_idle()?;
        }
        if let Some(effect) = global_effect {
            effect
                .consume_once()
                .map_err(|_| CompleteRuntimeError::GlobalActionEffect)?;
        }
        Ok(self.port.finish())
    }

    fn complete_idle(&self) -> Result<(), CompleteRuntimeError> {
        let Some((binding, _)) = self.source.active else {
            return Ok(());
        };
        let observation = self.observation(binding);
        if !observation.has_idle_snapshot() {
            return Ok(());
        }
        let owner =
            self.source.provider.owner.try_borrow().map_err(|_| {
                CompleteRuntimeError::Projection(WorkspaceProjectionError::OwnerBorrow)
            })?;
        let host = owner
            .coordinator
            .active_host()
            .ok_or(CompleteRuntimeError::Effect)?;
        let source = host.shared();
        let mut state = source
            .try_borrow_mut()
            .map_err(|_| CompleteRuntimeError::Projection(WorkspaceProjectionError::HostBorrow))?;
        if state.snapshot.is_read_only() {
            return Ok(());
        }
        crate::history_input::HistoryObservationFeeder::idle(&mut state, observation)
            .map_err(|error| CompleteRuntimeError::Projection(error.into()))
    }

    fn complete_effect(
        &mut self,
        effect: PendingDocumentEffect,
    ) -> Result<(), CompleteRuntimeError> {
        let Some((binding, _)) = self.source.active else {
            return effect.consume().map_err(|_| CompleteRuntimeError::Effect);
        };
        let observation = self.observation(binding);
        let provider = &self.source.provider;
        if effect.is_terminal_undo()
            || (effect.isolated_history_operation().is_some()
                && provider
                    .has_observed_history()
                    .map_err(CompleteRuntimeError::Projection)?)
        {
            return effect.restore_bound(observation, provider, &mut self.port);
        }
        Self::complete_document_observation(effect, observation)
    }

    fn complete_document_observation(
        effect: PendingDocumentEffect,
        observation: HistoryObservation,
    ) -> Result<(), CompleteRuntimeError> {
        if effect.is_single_document_text_edit() && observation.snapshots().is_ok() {
            return effect
                .consume_observed(observation)
                .map_err(|_| CompleteRuntimeError::Effect);
        }
        if effect.is_selection_only_document_effect() && observation.snapshots().is_ok() {
            return effect
                .consume_observed(observation)
                .map_err(|_| CompleteRuntimeError::Effect);
        }
        if effect.is_notification_only_document_effect() {
            return effect
                .consume_notification_idle(observation)
                .map_err(|_| CompleteRuntimeError::Effect);
        }
        effect.consume().map_err(|_| CompleteRuntimeError::Effect)
    }

    pub(super) fn observation(&self, binding: crate::HistoryBinding) -> HistoryObservation {
        HistoryObservation::new(
            self.port.time(),
            binding,
            self.port.before().clone(),
            self.port.after().clone(),
        )
    }
}
