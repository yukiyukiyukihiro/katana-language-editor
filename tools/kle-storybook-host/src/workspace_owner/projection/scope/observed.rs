use super::super::staging::ObservedDocumentEffectError;
use super::{WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceProjectionError};
use crate::{
    HistoryObservation, event_batch::EventBatch, search_navigation::delivery::DeliveryAttempt,
};
use crate::{
    effects::{BatchOptions, HostEffectApplier},
    search_navigation::ScrollBinding,
};
use katana_ui_core::text_surface::TextSurfaceHistoryOperation;

#[path = "observed_revision.rs"]
mod observed_revision;
use observed_revision::validate_edit_revision;

impl WorkspaceEffectScope {
    pub(in crate::workspace_owner::projection) fn restore_isolated_history(
        &self,
        revision: u64,
        observation: HistoryObservation,
        operation: katana_ui_core::text_surface::TextSurfaceHistoryOperation,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            super::super::WorkspaceLeaseProvider,
        >,
    ) -> WorkspaceEffectOutcome {
        self.with_owner(|owner| {
            self.restore_isolated_history_for_owner(owner, revision, observation, operation, editor)
        })
    }

    fn restore_isolated_history_for_owner(
        &self,
        owner: &mut super::WorkspaceAppOwner,
        revision: u64,
        observation: HistoryObservation,
        operation: katana_ui_core::text_surface::TextSurfaceHistoryOperation,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            super::super::WorkspaceLeaseProvider,
        >,
    ) -> WorkspaceEffectOutcome {
        if let Some(outcome) = self.guard(owner) {
            return outcome;
        }
        let Some(host) = owner.coordinator.active_host().cloned() else {
            return WorkspaceEffectOutcome::Rejected(crate::WorkspaceRejection::NonText);
        };
        if let Err(outcome) = validate_edit_revision(&host, revision) {
            return outcome;
        }
        let provider = editor.projection_provider().clone();
        if observation.binding != provider.binding_for_owner(owner, &host) {
            return WorkspaceEffectOutcome::Rejected(crate::WorkspaceRejection::BindingChanged);
        }
        self.restore_validated_history(owner, host, provider, observation, operation, editor)
    }

    fn restore_validated_history(
        &self,
        owner: &mut super::WorkspaceAppOwner,
        host: crate::FunctionalEditorHost,
        provider: super::super::WorkspaceLeaseProvider,
        observation: HistoryObservation,
        operation: katana_ui_core::text_surface::TextSurfaceHistoryOperation,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<
            super::super::WorkspaceLeaseProvider,
        >,
    ) -> WorkspaceEffectOutcome {
        let errors = host.effect_error_slot();
        if errors.try_borrow_mut().is_err() {
            return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow);
        }
        let redo = operation == TextSurfaceHistoryOperation::Redo;
        match crate::WorkspaceLeaseProvider::restore_history_for_owner(
            &provider,
            owner,
            redo,
            observation.binding,
            editor,
        ) {
            Ok(()) => self.finish_history_notice(&host),
            Err(error) => WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HistoryRestore(
                error.to_string(),
            )),
        }
    }

    fn finish_history_notice(&self, host: &crate::FunctionalEditorHost) -> WorkspaceEffectOutcome {
        let errors = host.effect_error_slot();
        let Ok(mut notice) = errors.try_borrow_mut() else {
            return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow);
        };
        let outcome = WorkspaceEffectOutcome::Applied;
        Self::record_notice(&mut notice, &outcome, !self.notice_is_protected());
        outcome
    }

    pub(super) fn apply_current(
        &self,
        host: &crate::FunctionalEditorHost,
        revision: u64,
        batch: EventBatch,
        settings: serde_json::Value,
        session: &mut super::super::super::document_search::DocumentSearchSession,
        observation: Option<HistoryObservation>,
    ) -> WorkspaceEffectOutcome {
        let errors = host.effect_error_slot();
        let mut notice = match errors.try_borrow_mut() {
            Ok(notice) => notice,
            Err(_) => return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow),
        };
        let Some(clear_error) = Self::should_clear_error(host, &batch) else {
            return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow);
        };
        let result = self.apply_to_host(host, revision, batch, settings, session, observation);
        let outcome = Self::classify(result);
        Self::record_notice(
            &mut notice,
            &outcome,
            clear_error && !self.notice_is_protected(),
        );
        outcome
    }

    fn apply_to_host(
        &self,
        host: &crate::FunctionalEditorHost,
        revision: u64,
        batch: EventBatch,
        settings: serde_json::Value,
        session: &mut super::super::super::document_search::DocumentSearchSession,
        observation: Option<HistoryObservation>,
    ) -> Result<(), crate::HostError> {
        Self::validate_observed_document(host, observation.as_ref())?;
        let binding = Some(ScrollBinding::Workspace(self.stamp.clone()));
        HostEffectApplier::apply_workspace_batch_with_options(
            &host.shared(),
            revision,
            self.projection,
            batch,
            binding,
            session,
            BatchOptions::new(Some(settings), observation),
        )
    }

    fn validate_observed_document(
        host: &crate::FunctionalEditorHost,
        observation: Option<&HistoryObservation>,
    ) -> Result<(), crate::HostError> {
        if observation
            .is_some_and(|observation| observation.binding.document != host.history_document_id())
        {
            return Err(crate::HostError::History(
                crate::HistoryTransitionError::BindingMismatch,
            ));
        }
        Ok(())
    }

    pub(in crate::workspace_owner::projection) fn consume_observed(
        &self,
        revision: u64,
        batch: EventBatch,
        delivery: Option<DeliveryAttempt>,
        observation: HistoryObservation,
    ) -> Result<(), ObservedDocumentEffectError> {
        let outcome = self.apply_with_observation(revision, batch, Some(observation));
        let result = Self::observed_result(&outcome);
        if result.is_err()
            && let Some(delivery) = delivery
        {
            delivery.reject();
        }
        self.result.record(outcome);
        result
    }

    fn observed_result(
        outcome: &WorkspaceEffectOutcome,
    ) -> Result<(), ObservedDocumentEffectError> {
        match outcome {
            WorkspaceEffectOutcome::Applied => Ok(()),
            WorkspaceEffectOutcome::Rejected(reason) => {
                Err(ObservedDocumentEffectError::Rejected(*reason))
            }
            WorkspaceEffectOutcome::OperationRejected(_) => {
                Err(ObservedDocumentEffectError::OperationRejected)
            }
            WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::Host(
                crate::HostError::InvalidHistoryObservation,
            )) => Err(ObservedDocumentEffectError::InvalidObservation),
            WorkspaceEffectOutcome::Fault(_) => Err(ObservedDocumentEffectError::Fault),
        }
    }
}
