use super::{HostError, State};
use katana_language_editor::markdown::{MarkdownEditor, MarkdownOperation};
use katana_ui_core::text_surface::{TextSurfaceFocusRequest, TextSurfaceFocusRequestToken};

impl State {
    pub(crate) fn apply_operation(
        &mut self,
        operation: MarkdownOperation,
    ) -> Result<(), HostError> {
        let next_focus_generation = self
            .authoring_focus_generation
            .checked_add(1)
            .ok_or(HostError::RevisionOverflow)?;
        let transaction = MarkdownEditor::transform(&self.snapshot, operation)?;
        self.apply_transaction(transaction)?;
        self.authoring_focus_generation = next_focus_generation;
        Ok(())
    }

    pub(crate) fn authoring_focus_request(&self) -> Option<TextSurfaceFocusRequest> {
        (self.authoring_focus_generation != 0).then(|| {
            TextSurfaceFocusRequest::new(
                TextSurfaceFocusRequestToken::new(format!(
                    "kle.authoring.focus.{}",
                    self.authoring_focus_generation
                )),
                true,
            )
        })
    }
}
