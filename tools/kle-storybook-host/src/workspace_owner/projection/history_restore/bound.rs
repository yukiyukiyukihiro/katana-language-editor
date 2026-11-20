use super::super::WorkspaceEffectScope;
use super::{
    HistoryBinding, HistoryComposition, HistoryRestoreExecutionError as Error, WorkspaceAppOwner,
    WorkspaceLeaseProvider,
};
use crate::{
    FunctionalEditorHost, HostError, WorkspaceEffectOutcome, history_input::HistoryRestoreInput,
    host::State,
};
use katana_language_editor_egui::ForwardedInput;

#[path = "bound/commit.rs"]
mod commit;
use commit::CandidatePlan;

type Port<'a> = ForwardedInput<'a, WorkspaceLeaseProvider>;
type Lease = super::EguiTextCommandSurfaceHostProjectionLease;

impl WorkspaceLeaseProvider {
    pub(in crate::workspace_owner::projection) fn restore_bound_history(
        &self,
        owner: &mut WorkspaceAppOwner,
        binding: HistoryBinding,
        input: HistoryRestoreInput,
        port: &mut Port<'_>,
        scope: &WorkspaceEffectScope,
    ) -> Result<(), Error> {
        let host = self.bound_host(owner, binding)?;
        let mut composition = Self::history_chrome_plans(owner)?;
        let source = host.shared();
        let mut state = source
            .try_borrow_mut()
            .map_err(|_| HostError::StateBorrowConflict)?;
        let clear_notice = self.preserved_notice.get() != Some(owner.projection.revision);
        let plan = CandidatePlan::prepare(self, owner, &host, &mut state, input, &mut composition)?;
        let result = plan.commit_for_host(port, &mut state, owner, &host, clear_notice, scope)?;
        result.map_err(|failure| {
            rollback_error(
                failure,
                rollback(self, owner, composition, &host, &mut state, port),
            )
        })
    }

    fn bound_host(
        &self,
        owner: &WorkspaceAppOwner,
        binding: HistoryBinding,
    ) -> Result<FunctionalEditorHost, Error> {
        let host = Self::active_history_host(owner)?;
        Self::validate_history_projection(owner, &host)?;
        if self.binding_for_owner(owner, &host) != binding {
            return Err(HostError::HistoryDocumentChanged.into());
        }
        Ok(host)
    }
}

fn rollback(
    provider: &WorkspaceLeaseProvider,
    owner: &mut WorkspaceAppOwner,
    mut composition: HistoryComposition,
    host: &FunctionalEditorHost,
    state: &mut State,
    port: &mut Port<'_>,
) -> Result<(), Error> {
    let revision = next_revision(state)?;
    let lease = composition.compose(provider, owner, host, state, revision)?;
    state.latest_projection_revision = revision;
    let _receipt = port.restore_before(lease)?;
    Ok(())
}

fn rollback_error(source: Error, rollback: Result<(), Error>) -> Error {
    match rollback {
        Ok(()) => source,
        Err(rollback) => Error::TerminalRollback {
            source: Box::new(source),
            rollback: Box::new(rollback),
        },
    }
}

fn next_revision(state: &State) -> Result<u64, HostError> {
    state
        .latest_projection_revision
        .checked_add(1)
        .ok_or(HostError::RevisionOverflow)
}
