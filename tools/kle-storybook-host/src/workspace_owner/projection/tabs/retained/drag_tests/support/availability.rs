use super::{Case, Port, TabCatalog, TestResult};
use crate::text_document_registry::direct_selection::fixture::{Payload, Records};
use crate::{TextDocumentRegistry, TextTabGroups, WorkspaceNavigationCoordinator};
use katana_ui_core::egui::text_command_surface::TabStripTabTarget;
use std::path::Path;

impl Case {
    pub(in crate::workspace_owner::projection::tabs::retained::drag_tests) fn availability_port(
        &mut self,
        path: &Path,
        pinned: bool,
    ) -> TestResult<Port> {
        self.availability_registry(path, pinned);
        let mut port = self.issue()?;
        port.target = self.availability_target(path)?;
        Ok(port)
    }

    fn availability_registry(&mut self, path: &Path, pinned: bool) {
        let mut registry = TextDocumentRegistry::new();
        Records::push(&mut registry, path, pinned, Payload::Unloaded);
        Records::push(&mut registry, &self.path, false, Payload::Unloaded);
        Records::active(&mut registry, Some(0));
        let mut owner = self.owner.borrow_mut();
        owner.coordinator = WorkspaceNavigationCoordinator::owner_test_registry(registry);
        owner.context.groups = TextTabGroups::new(Vec::new());
    }

    fn availability_target(&self, path: &Path) -> TestResult<TabStripTabTarget> {
        let owner = self.owner.borrow();
        let session = owner
            .projection
            .retained_tabs
            .as_ref()
            .ok_or("missing session")?;
        let shared = session.port.borrow();
        let catalog = &shared.as_ref().ok_or("missing issued catalog")?.catalog;
        Ok(catalog
            .tabs
            .iter()
            .find(|tab| tab.path == path)
            .ok_or("missing availability target")?
            .target
            .clone())
    }

    pub(in crate::workspace_owner::projection::tabs::retained::drag_tests) fn availability_catalog(
        &self,
    ) -> TestResult<TabCatalog> {
        let owner = self.owner.borrow();
        assert!(owner.context.groups.groups().is_empty());
        let mut catalog = TabCatalog::new(&owner)?;
        catalog.drag_offered = true;
        assert!(catalog.groups.is_empty());
        assert!(catalog.tabs.iter().all(|tab| tab.group.is_none()));
        Ok(catalog)
    }
}
