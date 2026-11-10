use super::WorkspaceNavigationCoordinator;
use crate::TextDocumentRegistry;
use crate::workspace_owner::{BindingClock, WorkspaceBulkClose};

impl WorkspaceNavigationCoordinator {
    pub(crate) fn finish_markdown_jump(&mut self, line: usize) {
        self.search_modal_open = false;
        if self.active_view_mode() == super::WorkspaceViewMode::PreviewOnly {
            self.set_active_view_mode(super::WorkspaceViewMode::CodeOnly);
        }
        self.scroll_to_line = Some(line);
    }

    pub(crate) fn seed_owner_binding(&mut self) {
        self.owner_binding = BindingClock::seeded(&self.registry);
    }

    pub(crate) fn observe_owner_binding(&mut self) {
        self.owner_binding.observe(&self.registry);
    }

    pub(crate) fn registry_for_owner(&self) -> &TextDocumentRegistry {
        &self.registry
    }

    pub(crate) fn owner_registry_step<T>(
        &mut self,
        operation: impl FnOnce(&mut TextDocumentRegistry) -> T,
    ) -> T {
        let outcome = operation(&mut self.registry);
        self.observe_owner_binding();
        outcome
    }

    pub(crate) fn bulk_close_for_owner(&mut self, action: WorkspaceBulkClose) {
        match action {
            WorkspaceBulkClose::Others(index) => self.registry.close_other_text(index),
            WorkspaceBulkClose::All => self.registry.close_all_text(),
            WorkspaceBulkClose::Right(index) => self.registry.close_right_text(index),
            WorkspaceBulkClose::Left(index) => self.registry.close_left_text(index),
        }
        self.observe_owner_binding();
    }

    pub(crate) fn force_close_for_owner(&mut self, index: usize) -> Option<std::path::PathBuf> {
        self.owner_registry_step(|registry| registry.force_close(index))
    }

    pub(crate) fn toggle_pin_for_owner(
        &mut self,
        index: usize,
        groups: &mut crate::TextTabGroups,
    ) -> Option<bool> {
        let outcome = self.registry.owner_toggle_pin(index, groups);
        self.observe_owner_binding();
        outcome
    }

    #[cfg(test)]
    /* WHY: 非active文書の表示モードも拒否後の不変条件に含めるため、test限定で値を複製する。 */
    pub(crate) fn owner_test_view_modes(
        &self,
    ) -> Vec<(std::path::PathBuf, super::WorkspaceViewMode)> {
        self.view_modes.clone()
    }

    #[cfg(test)]
    pub(crate) fn owner_test_registry(registry: TextDocumentRegistry) -> Self {
        Self {
            registry,
            ..Self::default()
        }
    }
}
