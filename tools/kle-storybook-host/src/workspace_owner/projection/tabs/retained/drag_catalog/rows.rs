use super::{IssuedDragCatalog, IssuedDragCatalogError};
use super::{TabCatalog, WorkspaceAppOwner};
use crate::workspace_owner::projection::tabs::catalog::TabRow;
use std::collections::HashMap;
use uuid::Uuid;

pub(super) struct IssuedRow {
    pub(super) target: katana_ui_core::egui::text_command_surface::TabStripTabTarget,
    pub(super) record: Uuid,
    pub(super) raw: usize,
    pub(super) occurrence: usize,
    pub(super) virtual_path: bool,
    pub(super) startable: bool,
}

impl IssuedDragCatalog {
    pub(super) fn rows(
        owner: &WorkspaceAppOwner,
        catalog: &TabCatalog,
    ) -> Result<Vec<IssuedRow>, IssuedDragCatalogError> {
        let registry = owner.coordinator.registry_for_owner();
        let mut records = HashMap::new();
        for raw in 0..registry.open_count() {
            let (id, path, _) = registry
                .owner_tab_record(raw)
                .ok_or(IssuedDragCatalogError::MissingRecord)?;
            if records.insert(id, (raw, path)).is_some() {
                return Err(IssuedDragCatalogError::DuplicateRecord);
            }
        }
        catalog
            .tabs
            .iter()
            .enumerate()
            .map(|(occurrence, tab)| Self::row(tab, occurrence, &records))
            .collect()
    }

    fn row(
        tab: &TabRow,
        occurrence: usize,
        records: &HashMap<Uuid, (usize, &std::path::Path)>,
    ) -> Result<IssuedRow, IssuedDragCatalogError> {
        let (raw, path) = records
            .get(&tab.identity)
            .ok_or(IssuedDragCatalogError::MissingRecord)?;
        if *path != tab.path.as_path() {
            return Err(IssuedDragCatalogError::MissingRecord);
        }
        Ok(IssuedRow {
            target: tab.target.clone(),
            record: tab.identity,
            raw: *raw,
            occurrence,
            virtual_path: tab.virtual_path,
            startable: tab.drag_source_allowed(),
        })
    }
}
