use super::EguiTextCommandSurfaceEditor;
use crate::host_projection_provider::PreparedUiSelectionRestore;
use crate::host_projection_provider::{HostProjectionProvider, HostUiSelectionRestoreError};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceRootFactoryError,
    KucUiSelectionObservation, KucUiSelectionRestoreRequest,
};

impl<Provider> EguiTextCommandSurfaceEditor<Provider>
where
    Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>,
{
    pub fn ui_selection_before_input(&self) -> KucUiSelectionObservation {
        self.binding.ui_selection_before_input()
    }

    /// host側の本文Undo/Redo確定後に呼び、KUC所有の選択だけを復元する。
    pub fn restore_ui_selection_once(
        &mut self,
        request: &KucUiSelectionRestoreRequest,
    ) -> Result<(), HostUiSelectionRestoreError<Provider::Error>> {
        self.binding.restore_ui_selection_once(request)
    }

    pub fn prepare_ui_selection_restore(
        &mut self,
    ) -> Result<PreparedUiSelectionRestore<'_>, HostUiSelectionRestoreError<Provider::Error>> {
        self.binding.prepare_ui_selection_restore()
    }

    /// source借用中のleaseで同期し、KUC復元前の借用ガードを返す。
    pub fn prepare_ui_selection_restore_with_lease(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Result<PreparedUiSelectionRestore<'_>, EguiTextCommandSurfaceRootFactoryError> {
        self.binding.prepare_ui_selection_restore_with_lease(lease)
    }
}
