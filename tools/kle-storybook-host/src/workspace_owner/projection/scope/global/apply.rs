use super::{
    GlobalOperationRequest, WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceProjectionError,
};
use crate::effects::{BatchOptions, HostEffectApplier};
use crate::event_batch::EventBatch;
use crate::search_navigation::ScrollBinding;
use crate::{
    FunctionalEditorHost, WorkspaceAppOwner, WorkspaceGlobalOperation, WorkspaceRejection,
};

impl WorkspaceEffectScope {
    pub(super) fn apply_global(
        &self,
        revision: u64,
        request: GlobalOperationRequest,
    ) -> WorkspaceEffectOutcome {
        self.with_owner(|owner| self.apply_global_to_owner(owner, revision, request))
    }

    fn apply_global_to_owner(
        &self,
        owner: &mut WorkspaceAppOwner,
        revision: u64,
        request: GlobalOperationRequest,
    ) -> WorkspaceEffectOutcome {
        if let Some(rejection) = self.guard(owner) {
            return rejection;
        }
        let Some(host) = owner.coordinator.active_host().cloned() else {
            return WorkspaceEffectOutcome::Rejected(WorkspaceRejection::NonText);
        };
        self.apply_global_current(owner, &host, revision, request)
    }

    fn apply_global_current(
        &self,
        owner: &mut WorkspaceAppOwner,
        host: &FunctionalEditorHost,
        revision: u64,
        request: GlobalOperationRequest,
    ) -> WorkspaceEffectOutcome {
        let errors = host.effect_error_slot();
        let mut notice = match errors.try_borrow_mut() {
            Ok(notice) => notice,
            Err(_) => return WorkspaceEffectOutcome::Fault(WorkspaceProjectionError::HostBorrow),
        };
        let clear = match clears_notice(host, request) {
            Ok(clear) => clear,
            Err(error) => return Self::classify(Err(error)),
        };
        let result = self.execute_global_batch(owner, host, revision, request);
        let outcome = Self::classify(result);
        Self::record_notice(&mut notice, &outcome, clear);
        outcome
    }

    fn execute_global_batch(
        &self,
        owner: &mut WorkspaceAppOwner,
        host: &FunctionalEditorHost,
        revision: u64,
        request: GlobalOperationRequest,
    ) -> Result<(), crate::HostError> {
        let options = BatchOptions::for_ui_root(
            Some(owner.context.documents.settings()),
            crate::effects::ObservationMode::NoObservation,
        )
        .with_global_operation(request);
        HostEffectApplier::apply_workspace_batch_with_options(
            &host.shared(),
            revision,
            self.projection,
            EventBatch {
                text: Vec::new(),
                toolbar: Vec::new(),
                search: Vec::new(),
            },
            Some(ScrollBinding::Workspace(self.stamp.clone())),
            &mut owner.document_search,
            options,
        )
    }
}

fn clears_notice(
    host: &FunctionalEditorHost,
    request: GlobalOperationRequest,
) -> Result<bool, crate::HostError> {
    let shared = host.shared();
    let state = shared
        .try_borrow()
        .map_err(|_| crate::HostError::StateBorrowConflict)?;
    Ok(request.operation == WorkspaceGlobalOperation::Save && state.is_dirty())
}
