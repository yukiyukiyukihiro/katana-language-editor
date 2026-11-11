use super::{ExpectedDocument as Doc, InputFailure, ORIGINAL, StorybookHost};
use crate::functional_run::FunctionalRunState;
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass;
use std::path::Path;

impl StorybookHost {
    pub(crate) fn check_bold_history(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.prepare_input_case(root)?;
        self.input_focus_text()?;
        self.input_events(FunctionalRunState::select_all())?;
        self.expect_document("select all", root, Doc::SELECTED)?;
        self.input_click("bold", KucInteractionActionClass::FloatingToolbar)?;
        self.expect_document("bold", root, Doc::BOLDED)?;
        self.expect_case_disk(root, ORIGINAL)?;
        self.input_toolbar("undo")?;
        self.expect_document("undo bold", root, Doc::UNDO_BOLD)?;
        self.expect_case_disk(root, ORIGINAL)?;
        self.input_toolbar("redo")?;
        self.expect_document("redo bold", root, Doc::REDO_BOLD)?;
        self.expect_case_disk(root, ORIGINAL)
    }
}
