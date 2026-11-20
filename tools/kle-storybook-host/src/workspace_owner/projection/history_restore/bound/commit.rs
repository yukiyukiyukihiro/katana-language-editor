use super::{
    Error, FunctionalEditorHost, HistoryComposition, HistoryRestoreInput, HostError, Lease, Port,
    State, WorkspaceAppOwner, WorkspaceEffectOutcome, WorkspaceEffectScope, WorkspaceLeaseProvider,
    next_revision,
};
use crate::{
    history_input::PreparedHistoryCandidate,
    workspace_owner::document_search::DocumentSearchSession,
};
use std::rc::Rc;

pub(super) struct CandidatePlan {
    lease: Lease,
    prepared: PreparedHistoryCandidate,
    revision: u64,
    session: DocumentSearchSession,
}

struct CommitTarget<'a> {
    state: &'a mut State,
    session: &'a mut DocumentSearchSession,
    notice: &'a mut Option<String>,
    clear_notice: bool,
    scope: &'a WorkspaceEffectScope,
}

impl CandidatePlan {
    pub(super) fn prepare(
        provider: &WorkspaceLeaseProvider,
        owner: &mut WorkspaceAppOwner,
        host: &FunctionalEditorHost,
        state: &mut State,
        input: HistoryRestoreInput,
        composition: &mut HistoryComposition,
    ) -> Result<Self, Error> {
        let prepared = PreparedHistoryCandidate::prepare_restore(state, input)?;
        let revision = next_revision(state)?;
        let mut session = owner.document_search.clone();
        session.capture(prepared.candidate());
        let lease = composition.compose(provider, owner, host, prepared.candidate(), revision)?;
        state.latest_projection_revision = revision;
        Ok(Self {
            lease,
            prepared,
            revision,
            session,
        })
    }

    pub(super) fn commit_for_host(
        self,
        port: &mut Port<'_>,
        state: &mut State,
        owner: &mut WorkspaceAppOwner,
        host: &FunctionalEditorHost,
        clear_notice: bool,
        scope: &WorkspaceEffectScope,
    ) -> Result<Result<(), Error>, HostError> {
        let errors = host.effect_error_slot();
        let mut notice = errors
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        let result = self.commit(
            port,
            CommitTarget {
                state,
                session: &mut owner.document_search,
                notice: &mut notice,
                clear_notice,
                scope,
            },
        );
        drop(notice);
        Ok(result)
    }

    fn commit(self, port: &mut Port<'_>, target: CommitTarget<'_>) -> Result<(), Error> {
        let Self {
            lease,
            prepared,
            revision,
            session,
        } = self;
        let request = Rc::new(prepared.target_snapshot().restore_request());
        let receipt = restore_candidate(port, lease, request)?;
        target.finish(receipt, prepared, revision, session);
        Ok(())
    }
}

impl CommitTarget<'_> {
    fn finish(
        self,
        receipt: katana_language_editor_egui::RestoredUiSelection<'_>,
        mut prepared: PreparedHistoryCandidate,
        revision: u64,
        next_session: DocumentSearchSession,
    ) {
        prepared.complete_ui_restore();
        let (mut candidate, _, journal) = prepared.into_parts();
        candidate.latest_projection_revision = revision;
        *self.state = candidate;
        journal.commit();
        *self.session = next_session;
        if self.clear_notice {
            *self.notice = None;
        }
        self.scope.record_outcome(WorkspaceEffectOutcome::Applied);
        drop(receipt);
    }
}

fn restore_candidate<'borrow>(
    port: &'borrow mut Port<'_>,
    lease: Lease,
    request: Rc<katana_ui_core::egui::text_command_surface::KucUiSelectionRestoreRequest>,
) -> Result<katana_language_editor_egui::RestoredUiSelection<'borrow>, Error> {
    let receipt = port.restore_candidate(lease, Rc::clone(&request))?;
    if !receipt.matches_request(&request) {
        return Err(Error::ReceiptMismatch);
    }
    Ok(receipt)
}
