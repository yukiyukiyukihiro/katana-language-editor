use katana_ui_core::egui::text_command_surface::{
    SelectionDialogProjectionError, SelectionDialogProjectionLease,
};

impl super::KucRootBinding {
    pub fn synchronize_selection_dialog(
        &mut self,
        lease: SelectionDialogProjectionLease,
    ) -> Result<bool, SelectionDialogProjectionError> {
        self.root.synchronize_selection_dialog(lease)
    }
}
