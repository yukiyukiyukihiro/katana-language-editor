use super::{WorkspaceAppOwner, WorkspaceLeaseProvider, WorkspaceProjectionError, chrome};
use crate::{FunctionalEditorHost, HistoryBinding, HistoryRestoreExecutionError};
use katana_language_editor::HostProjectionProvider;
use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease;

struct HistoryComposition {
    stamp: super::WorkspaceBindingStamp,
    plans: (
        Option<chrome::WorkspaceChromeLease>,
        Option<chrome::WorkspaceChromeLease>,
    ),
}

impl HistoryComposition {
    fn compose(
        &mut self,
        provider: &WorkspaceLeaseProvider,
        owner: &mut WorkspaceAppOwner,
        host: &FunctionalEditorHost,
        state: &crate::host::State,
        revision: u64,
    ) -> Result<EguiTextCommandSurfaceHostProjectionLease, HistoryRestoreExecutionError> {
        let chrome = self
            .plans
            .0
            .take()
            .or_else(|| self.plans.1.take())
            .ok_or(WorkspaceProjectionError::HistoryChromePlanConsumed)?;
        let scope = provider.effect_scope(owner, &self.stamp, revision);
        let base = host.restore_lease(state, revision, Some(scope))?;
        let lease = chrome
            .with_activity(std::rc::Rc::clone(&provider.activity))
            .compose(base, revision, state.is_dirty())?;
        owner.projection.revision = revision;
        Ok(lease)
    }
}

impl WorkspaceLeaseProvider {
    pub(crate) fn has_observed_history(&self) -> Result<bool, WorkspaceProjectionError> {
        let owner = self
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let host = Self::active_history_host(&owner)?;
        let shared = host.shared();
        let state = shared
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
        Ok(matches!(
            state.history,
            crate::host_history::HistoryOwner::Observed(_)
        ))
    }

    pub(super) fn binding_for_owner(
        &self,
        _owner: &WorkspaceAppOwner,
        host: &FunctionalEditorHost,
    ) -> HistoryBinding {
        host.history_binding(self.tab_root)
    }
    pub fn active_history_binding(
        &self,
    ) -> Result<Option<HistoryBinding>, WorkspaceProjectionError> {
        let owner = self
            .owner
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        let Some(host) = owner.coordinator.active_host() else {
            return Ok(None);
        };
        Self::validate_history_projection(&owner, host)?;
        Ok(Some(host.history_binding(self.tab_root)))
    }

    pub fn restore_history_with_ui<Provider>(
        &self,
        redo: bool,
        binding: HistoryBinding,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<Provider>,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    {
        let mut owner = self
            .owner
            .try_borrow_mut()
            .map_err(|_| WorkspaceProjectionError::OwnerBorrow)?;
        Self::restore_history_with_owner(self, &mut owner, redo, binding, editor)
    }

    fn restore_history_with_owner<Provider>(
        provider: &Self,
        owner: &mut WorkspaceAppOwner,
        redo: bool,
        binding: HistoryBinding,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<Provider>,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    {
        let host = Self::active_history_host(owner)?;
        Self::validate_history_projection(owner, &host)?;
        let composition = Self::history_chrome_plans(owner)?;
        provider.execute_history_restore(owner, host, redo, binding, editor, composition)
    }

    pub(super) fn restore_history_for_owner<Provider>(
        provider: &Self,
        owner: &mut WorkspaceAppOwner,
        redo: bool,
        binding: HistoryBinding,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<Provider>,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    {
        Self::restore_history_with_owner(provider, owner, redo, binding, editor)
    }

    fn execute_history_restore<Provider>(
        &self,
        owner: &mut WorkspaceAppOwner,
        host: FunctionalEditorHost,
        redo: bool,
        binding: HistoryBinding,
        editor: &mut katana_language_editor_egui::EguiTextCommandSurfaceEditor<Provider>,
        composition: HistoryComposition,
    ) -> Result<(), HistoryRestoreExecutionError>
    where
        Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
    {
        let mut composition = composition;
        host.restore_history_with_composition(redo, binding, editor, |state, revision| {
            composition.compose(self, owner, &host, state, revision)
        })
    }

    fn history_chrome_plans(
        owner: &mut WorkspaceAppOwner,
    ) -> Result<HistoryComposition, WorkspaceProjectionError> {
        let stamp = owner.binding_stamp()?;
        let candidate = chrome::WorkspaceChromeLease::capture_history(owner, &stamp)?;
        let rollback = chrome::WorkspaceChromeLease::capture_history(owner, &stamp)?;
        Ok(HistoryComposition {
            stamp,
            plans: (Some(candidate), Some(rollback)),
        })
    }

    fn active_history_host(
        owner: &WorkspaceAppOwner,
    ) -> Result<FunctionalEditorHost, WorkspaceProjectionError> {
        owner
            .coordinator
            .active_host()
            .cloned()
            .ok_or(WorkspaceProjectionError::MissingActiveHost)
    }

    fn validate_history_projection(
        owner: &WorkspaceAppOwner,
        host: &FunctionalEditorHost,
    ) -> Result<(), WorkspaceProjectionError> {
        let shared = host.shared();
        let state = shared
            .try_borrow()
            .map_err(|_| WorkspaceProjectionError::HostBorrow)?;
        if owner.projection.revision != state.latest_projection_revision {
            return Err(WorkspaceProjectionError::StaleHistoryProjection {
                owner: owner.projection.revision,
                host: state.latest_projection_revision,
            });
        }
        Ok(())
    }
}
