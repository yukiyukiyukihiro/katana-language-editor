use katana_ui_core::egui::text_command_surface::{
    SelectionDialogProjectionError, SelectionDialogProjectionLease,
};

impl<Provider> super::HostProjectionBinding<Provider>
where
    Provider: super::HostProjectionProvider<
        Lease = katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostProjectionLease,
    >,
{
    pub fn synchronize_selection_dialog(
        &mut self,
        lease: SelectionDialogProjectionLease,
    ) -> Result<bool, SelectionDialogProjectionError> {
        self.binding.synchronize_selection_dialog(lease)
    }
}
