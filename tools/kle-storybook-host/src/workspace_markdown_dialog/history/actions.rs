use katana_ui_core::egui::text_command_surface::KucDialogTarget;

#[derive(Debug)]
pub struct WorkspaceMarkdownHistoryActions {
    pub(super) revision: u64,
    pub(super) targets: Vec<(KucDialogTarget, String)>,
}
