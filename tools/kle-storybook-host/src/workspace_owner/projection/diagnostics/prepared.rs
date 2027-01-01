use super::{
    DocumentSelectionReport, HostError, Uuid, WorkspaceAppOwner,
    WorkspaceDiagnosticNavigationError, WorkspaceDiagnosticRow, WorkspaceOperation,
};
use crate::FunctionalEditorHost;
use crate::text_document_registry::direct_selection::RequestedMaterializeError;
use std::path::{Path, PathBuf};

pub(super) struct PreparedDiagnosticJump {
    path: PathBuf,
    line: usize,
    slot: usize,
    identity: Uuid,
    loaded: Option<FunctionalEditorHost>,
}

impl WorkspaceDiagnosticRow {
    pub(super) fn prepare_jump(
        &self,
        owner: &WorkspaceAppOwner,
    ) -> Result<PreparedDiagnosticJump, WorkspaceDiagnosticNavigationError> {
        let path = &self.diagnostic.file;
        let slot = self.current_slot(owner, path)?;
        let expected = owner
            .diagnostics
            .text_for_path(path)
            .ok_or(WorkspaceDiagnosticNavigationError::StaleDiagnostic)?;
        let loaded = prepare_host(owner, path, slot, expected)?;
        Ok(PreparedDiagnosticJump {
            path: path.clone(),
            line: self.diagnostic.range.start_line,
            slot,
            identity: self.record,
            loaded,
        })
    }

    fn current_slot(
        &self,
        owner: &WorkspaceAppOwner,
        path: &Path,
    ) -> Result<usize, WorkspaceDiagnosticNavigationError> {
        if owner.diagnostics.row_id(path, self.index) != Some(self.cache_id) {
            return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
        }
        registered_slot(owner, path, self.record)
    }
}

impl PreparedDiagnosticJump {
    pub(super) fn commit(
        mut self,
        owner: &mut WorkspaceAppOwner,
    ) -> Result<WorkspaceOperation<DocumentSelectionReport>, WorkspaceDiagnosticNavigationError>
    {
        if registered_slot(owner, &self.path, self.identity)? != self.slot {
            return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
        }
        let operation = owner.run(|owner| -> Result<_, WorkspaceDiagnosticNavigationError> {
            self.install_if_unloaded(owner)?;
            Ok(owner.markdown_jump_model(&self.path, self.line))
        })?;
        let outcome = operation.outcome?;
        owner.bind_markdown_jump(operation.binding_epoch.is_ok())?;
        Ok(WorkspaceOperation {
            outcome,
            binding_epoch: operation.binding_epoch,
        })
    }
    fn install_if_unloaded(
        &mut self,
        owner: &mut WorkspaceAppOwner,
    ) -> Result<(), WorkspaceDiagnosticNavigationError> {
        let Some(loaded) = self.loaded.take() else {
            return Ok(());
        };
        let installed = owner
            .coordinator
            .owner_registry_step(|registry| {
                registry.install_registered_candidate(self.slot, &self.path, self.identity, loaded)
            })
            .map_err(|error| match error {
                RequestedMaterializeError::Host(error) => {
                    WorkspaceDiagnosticNavigationError::Source(error)
                }
                RequestedMaterializeError::InvalidSlot(_)
                | RequestedMaterializeError::PathMismatch { .. } => {
                    WorkspaceDiagnosticNavigationError::StaleDiagnostic
                }
            })?;
        if !installed {
            return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
        }
        Ok(())
    }
}

fn registered_slot(
    owner: &WorkspaceAppOwner,
    path: &Path,
    identity: Uuid,
) -> Result<usize, WorkspaceDiagnosticNavigationError> {
    let registry = owner.coordinator.registry_for_owner();
    let slot = registry
        .first_registered(path)
        .ok_or(WorkspaceDiagnosticNavigationError::StaleDiagnostic)?
        .slot;
    if !registry
        .owner_tab_record(slot)
        .is_some_and(|(id, _, _)| id == identity)
    {
        return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
    }
    Ok(slot)
}

fn prepare_host(
    owner: &WorkspaceAppOwner,
    path: &Path,
    slot: usize,
    expected: &str,
) -> Result<Option<FunctionalEditorHost>, WorkspaceDiagnosticNavigationError> {
    let registry = owner.coordinator.registry_for_owner();
    let (_, host) = registry
        .owner_text_record_at(slot)
        .ok_or(WorkspaceDiagnosticNavigationError::StaleDiagnostic)?;
    if let Some(host) = host {
        check_host_text(host, expected)?;
        return Ok(None);
    }
    if path.to_string_lossy().starts_with("Katana://") {
        return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
    }
    let loaded = registry.load_registered_candidate(path, owner.context.policy.read_only)?;
    check_host_text(&loaded, expected)?;
    Ok(Some(loaded))
}

fn check_host_text(
    host: &FunctionalEditorHost,
    expected: &str,
) -> Result<(), WorkspaceDiagnosticNavigationError> {
    let shared = host.shared();
    let state = shared
        .try_borrow()
        .map_err(|_| HostError::StateBorrowConflict)?;
    if state.snapshot().text() != expected {
        return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
    }
    Ok(())
}
