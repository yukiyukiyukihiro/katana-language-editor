use super::KucRootBinding;
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostProjectionLease, EguiTextCommandSurfaceRootFactoryError,
    KucUiSelectionObservation, KucUiSelectionRestoreError, KucUiSelectionRestoreRequest,
};

impl KucRootBinding {
    pub fn ui_selection_before_input(&self) -> KucUiSelectionObservation {
        self.root.ui_selection_before_input()
    }

    /// 本文を同期済みのrootへ、KUCの復元要求をそのまま渡す。
    pub fn restore_ui_selection_once(
        &mut self,
        request: &KucUiSelectionRestoreRequest,
    ) -> Result<(), KucUiSelectionRestoreError> {
        self.root.restore_ui_selection_once(request)
    }

    pub(crate) fn synchronize_for_ui_restore(
        &mut self,
        lease: EguiTextCommandSurfaceHostProjectionLease,
    ) -> Result<(), EguiTextCommandSurfaceRootFactoryError> {
        self.root.synchronize_with_lease(lease).map(|_| ())
    }
}
