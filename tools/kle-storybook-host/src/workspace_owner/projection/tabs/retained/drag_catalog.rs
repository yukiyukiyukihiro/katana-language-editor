use super::{TabCatalog, WorkspaceAppOwner};
use crate::workspace_owner::projection::tabs::catalog::RootRow;
use katana_ui_core::egui::text_command_surface::{TabStripTabPlacement, TabStripTabTarget};
use uuid::Uuid;

mod rows;
use rows::IssuedRow;

#[derive(Debug)]
pub(super) enum IssuedDragCatalogError {
    MissingRecord,
    DuplicateRecord,
    InvalidOrder,
}

pub(super) struct IssuedDragCatalog {
    pub(super) generation: Uuid,
    offered: bool,
    rows: Vec<IssuedRow>,
    visible: Vec<usize>,
}

impl IssuedDragCatalog {
    pub(super) fn new(
        owner: &WorkspaceAppOwner,
        catalog: &TabCatalog,
    ) -> Result<Self, IssuedDragCatalogError> {
        if !catalog.drag_offered {
            return Ok(Self {
                generation: owner.tab_model_generation(),
                offered: false,
                rows: Vec::new(),
                visible: Vec::new(),
            });
        }
        let rows = Self::rows(owner, catalog)?;
        let visible = Self::visible(catalog)?;
        Ok(Self {
            generation: owner.tab_model_generation(),
            offered: true,
            rows,
            visible,
        })
    }

    fn visible(catalog: &TabCatalog) -> Result<Vec<usize>, IssuedDragCatalogError> {
        let mut visible = Vec::new();
        let mut tabs = vec![false; catalog.tabs.len()];
        let mut groups = vec![false; catalog.groups.len()];
        for item in &catalog.order {
            match *item {
                RootRow::Tab(index) => {
                    Self::add_tab(catalog, &mut tabs, &mut visible, index, None, true)?
                }
                RootRow::Group(index) => {
                    Self::add_group(catalog, &mut tabs, &mut groups, &mut visible, index)?
                }
            }
        }
        if tabs.contains(&false) || groups.contains(&false) {
            return Err(IssuedDragCatalogError::InvalidOrder);
        }
        Ok(visible)
    }

    fn add_group(
        catalog: &TabCatalog,
        tabs: &mut [bool],
        groups: &mut [bool],
        visible: &mut Vec<usize>,
        index: usize,
    ) -> Result<(), IssuedDragCatalogError> {
        let group = catalog
            .groups
            .get(index)
            .ok_or(IssuedDragCatalogError::InvalidOrder)?;
        let seen = groups
            .get_mut(index)
            .ok_or(IssuedDragCatalogError::InvalidOrder)?;
        if std::mem::replace(seen, true) {
            return Err(IssuedDragCatalogError::InvalidOrder);
        }
        for &member in &group.members {
            Self::add_tab(
                catalog,
                tabs,
                visible,
                member,
                Some(&group.id),
                !group.collapsed,
            )?;
        }
        Ok(())
    }

    fn add_tab(
        catalog: &TabCatalog,
        tabs: &mut [bool],
        visible: &mut Vec<usize>,
        index: usize,
        group: Option<&String>,
        shown: bool,
    ) -> Result<(), IssuedDragCatalogError> {
        let tab = catalog
            .tabs
            .get(index)
            .ok_or(IssuedDragCatalogError::InvalidOrder)?;
        let seen = tabs
            .get_mut(index)
            .ok_or(IssuedDragCatalogError::InvalidOrder)?;
        if std::mem::replace(seen, true) || tab.group.as_ref() != group {
            return Err(IssuedDragCatalogError::InvalidOrder);
        }
        if shown {
            visible.push(index);
        }
        Ok(())
    }

    pub(super) fn source(&self, target: &TabStripTabTarget) -> Option<(usize, Uuid, usize, bool)> {
        let row = self.rows.iter().position(|row| &row.target == target)?;
        let source = &self.rows[row];
        (self.offered && source.startable && self.visible.contains(&row)).then_some((
            source.raw,
            source.record,
            source.occurrence,
            source.virtual_path,
        ))
    }

    pub(super) fn visible_raw(&self) -> Vec<usize> {
        self.visible.iter().map(|&row| self.rows[row].raw).collect()
    }

    pub(super) fn boundary(&self, placement: &TabStripTabPlacement) -> Option<usize> {
        match placement {
            TabStripTabPlacement::Before(target) => self.position(target),
            TabStripTabPlacement::After(target) => {
                self.position(target).map(|position| position + 1)
            }
            TabStripTabPlacement::EndOfStrip => Some(self.visible.len()),
            TabStripTabPlacement::InGroup(_) | TabStripTabPlacement::NewGroup => None,
        }
    }

    fn position(&self, target: &TabStripTabTarget) -> Option<usize> {
        self.visible
            .iter()
            .position(|&row| &self.rows[row].target == target)
    }
}
