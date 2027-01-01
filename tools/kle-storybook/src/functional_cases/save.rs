use super::{BOLD, ExpectedDocument as Doc, InputFailure, StorybookHost};
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass;
use std::path::Path;

impl StorybookHost {
    pub(crate) fn input_save(&mut self) -> Result<(), InputFailure> {
        self.input_context_open()?;
        self.input_click("save", KucInteractionActionClass::ContextMenuItem)
    }

    pub(crate) fn check_save_history(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.check_bold_history(root)?;
        self.input_save()?;
        self.expect_case_disk(root, BOLD)?;
        self.expect_document("saved", root, Doc::SAVED)?;
        self.input_toolbar("undo")?;
        self.expect_document("undo after save", root, Doc::UNDO_SAVED)?;
        self.expect_case_disk(root, BOLD)?;
        self.input_toolbar("redo")?;
        self.expect_document("redo after save", root, Doc::REDO_SAVED)?;
        self.expect_case_disk(root, BOLD)
    }
}
