use super::{WorkspaceAppOwner, WorkspaceBindingStamp, WorkspaceLeaseProvider};
use crate::{DocumentSelectionReport, HostError, WorkspaceOperation, WorkspaceOwnerFault};
use katana_markdown_linter::rules::markdown::MarkdownDiagnostic;
use katana_ui_core::molecule::DiagnosticId;
use uuid::Uuid;
mod prepared;
mod presentation;

pub struct WorkspaceDiagnosticNavigation {
    projection: DiagnosticProjectionStamp,
    rows: Vec<WorkspaceDiagnosticRow>,
}

#[derive(Clone)]
pub(super) struct DiagnosticProjectionStamp {
    root: Uuid,
    binding: WorkspaceBindingStamp,
    revision: u64,
}

impl DiagnosticProjectionStamp {
    pub(super) fn new(root: Uuid, revision: u64, binding: WorkspaceBindingStamp) -> Self {
        Self {
            root,
            revision,
            binding,
        }
    }

    fn same_as(&self, other: &Self) -> bool {
        self.root == other.root
            && self.revision == other.revision
            && self.binding.same_navigation_binding(&other.binding)
    }
}

pub struct WorkspaceDiagnosticRow {
    id: DiagnosticId,
    cache_id: Uuid,
    record: Uuid,
    index: usize,
    diagnostic: MarkdownDiagnostic,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceDiagnosticNavigationError {
    #[error("workspace owner is borrowed")]
    OwnerBorrow,
    #[error("diagnostic target belongs to another root or an expired projection")]
    StaleProjection,
    #[error("diagnostic target was not in the issued projection")]
    UnknownTarget,
    #[error("diagnostic target is no longer current")]
    StaleDiagnostic,
    #[error("diagnostic location cannot be represented by the UI")]
    InvalidDisplayLocation,
    #[error(transparent)]
    Owner(#[from] WorkspaceOwnerFault),
    #[error(transparent)]
    Source(#[from] HostError),
}

impl WorkspaceDiagnosticNavigation {
    pub fn rows(&self) -> &[WorkspaceDiagnosticRow] {
        &self.rows
    }
}

impl WorkspaceDiagnosticRow {
    pub fn id(&self) -> &DiagnosticId {
        &self.id
    }
}

impl WorkspaceLeaseProvider {
    pub fn diagnostic_navigation(
        &self,
    ) -> Result<WorkspaceDiagnosticNavigation, WorkspaceDiagnosticNavigationError> {
        let owner = self
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceDiagnosticNavigationError::OwnerBorrow)?;
        Ok(WorkspaceDiagnosticNavigation {
            projection: self.current_diagnostic_projection(&owner)?.clone(),
            rows: diagnostic_rows(&owner),
        })
    }

    pub fn activate_diagnostic(
        &self,
        navigation: WorkspaceDiagnosticNavigation,
        id: &DiagnosticId,
    ) -> Result<WorkspaceOperation<DocumentSelectionReport>, WorkspaceDiagnosticNavigationError>
    {
        let mut owner = self
            .owner
            .try_borrow_mut()
            .map_err(|_| WorkspaceDiagnosticNavigationError::OwnerBorrow)?;
        if !navigation
            .projection
            .same_as(self.current_diagnostic_projection(&owner)?)
        {
            return Err(WorkspaceDiagnosticNavigationError::StaleProjection);
        }
        let row = navigation
            .rows
            .into_iter()
            .find(|row| &row.id == id)
            .ok_or(WorkspaceDiagnosticNavigationError::UnknownTarget)?;
        row.prepare_jump(&owner)?.commit(&mut owner)
    }

    fn current_diagnostic_projection<'a>(
        &self,
        owner: &'a WorkspaceAppOwner,
    ) -> Result<&'a DiagnosticProjectionStamp, WorkspaceDiagnosticNavigationError> {
        let current = DiagnosticProjectionStamp::new(
            self.tab_root,
            owner.projection.revision,
            owner.binding_stamp()?,
        );
        owner
            .projection
            .diagnostic_projection
            .as_ref()
            .filter(|issued| issued.same_as(&current))
            .ok_or(WorkspaceDiagnosticNavigationError::StaleProjection)
    }
}

fn diagnostic_rows(owner: &WorkspaceAppOwner) -> Vec<WorkspaceDiagnosticRow> {
    let registry = owner.coordinator.registry_for_owner();
    registry
        .owner_diagnostic_records()
        .flat_map(|(slot, path, _)| {
            registry
                .owner_tab_record(slot)
                .into_iter()
                .flat_map(move |(record, _, _)| {
                    owner
                        .diagnostics
                        .for_path(path)
                        .iter()
                        .enumerate()
                        .filter_map(move |(index, diagnostic)| {
                            diagnostic.official_meta.as_ref()?;
                            let cache_id = owner.diagnostics.row_id(path, index)?;
                            Some(WorkspaceDiagnosticRow {
                                id: DiagnosticId::new(format!("{record}:{cache_id}")),
                                cache_id,
                                record,
                                index,
                                diagnostic: diagnostic.clone(),
                            })
                        })
                })
        })
        .collect()
}

#[cfg(test)]
mod tests;
