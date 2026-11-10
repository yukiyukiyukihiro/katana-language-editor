use katana_ui_core::egui::text_command_surface::KucDialogTarget;

pub(super) use crate::search_dialog_option::SearchDialogOption as FilenameSearchOption;

use super::FilenameDialogSession;

impl FilenameDialogSession {
    pub(crate) fn mode_target() -> KucDialogTarget {
        KucDialogTarget::from_opaque_bytes(b"filename")
    }
}
