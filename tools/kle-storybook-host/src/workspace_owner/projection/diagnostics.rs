use super::{WorkspaceAppOwner, WorkspaceBindingStamp, WorkspaceLeaseProvider};
use crate::{DocumentSelectionReport, HostError, WorkspaceOperation, WorkspaceOwnerFault};
use katana_markdown_linter::rules::markdown::MarkdownDiagnostic;
use katana_ui_core::molecule::DiagnosticId;
use uuid::Uuid;

pub struct WorkspaceDiagnosticNavigation {
    root: Uuid,
    binding: WorkspaceBindingStamp,
    revision: u64,
    rows: Vec<WorkspaceDiagnosticRow>,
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

    pub fn diagnostic(&self) -> &MarkdownDiagnostic {
        &self.diagnostic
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
        if owner.projection.diagnostic_root != Some((self.tab_root, owner.projection.revision)) {
            return Err(WorkspaceDiagnosticNavigationError::StaleProjection);
        }
        Ok(WorkspaceDiagnosticNavigation {
            root: self.tab_root,
            binding: owner.binding_stamp()?,
            revision: owner.projection.revision,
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
        if navigation.root != self.tab_root
            || owner.projection.diagnostic_root != Some((self.tab_root, navigation.revision))
            || navigation.revision != owner.projection.revision
            || !navigation
                .binding
                .same_navigation_binding(&owner.binding_stamp()?)
        {
            return Err(WorkspaceDiagnosticNavigationError::StaleProjection);
        }
        let row = navigation
            .rows
            .into_iter()
            .find(|row| &row.id == id)
            .ok_or(WorkspaceDiagnosticNavigationError::UnknownTarget)?;
        row.validate(&owner)?;
        owner
            .select_document_and_jump(&row.diagnostic.file, row.diagnostic.range.start_line)
            .map_err(Into::into)
    }
}

impl WorkspaceDiagnosticRow {
    fn validate(
        &self,
        owner: &WorkspaceAppOwner,
    ) -> Result<(), WorkspaceDiagnosticNavigationError> {
        let path = &self.diagnostic.file;
        let registry = owner.coordinator.registry_for_owner();
        let found = registry
            .owner_open_records()
            .enumerate()
            .find(|(slot, (candidate, _))| {
                *candidate == path
                    && registry
                        .owner_tab_record(*slot)
                        .is_some_and(|(id, _, _)| id == self.record)
            });
        let Some((_, (_, host))) = found else {
            return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
        };
        if owner.diagnostics.row_id(path, self.index) != Some(self.cache_id) {
            return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
        }
        let text = super::super::diagnostic_sources::source_text(path, host)?;
        if !text
            .as_deref()
            .is_some_and(|text| owner.diagnostics.matches_text(path, text))
        {
            return Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic);
        }
        Ok(())
    }
}

fn diagnostic_rows(owner: &WorkspaceAppOwner) -> Vec<WorkspaceDiagnosticRow> {
    let registry = owner.coordinator.registry_for_owner();
    registry
        .owner_open_records()
        .enumerate()
        .flat_map(|(slot, (path, _))| {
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
