use katana_ui_core::egui::text_command_surface::KucDialogTarget;

use super::WorkspaceMarkdownDialogSession;

impl WorkspaceMarkdownDialogSession {
    pub(crate) fn mode_target() -> KucDialogTarget {
        KucDialogTarget::from_opaque_bytes(b"markdown-content")
    }
}
