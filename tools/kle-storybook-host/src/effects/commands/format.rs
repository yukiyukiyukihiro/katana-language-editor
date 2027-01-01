use crate::{FormatPreparationKind, FormatSettings, HostError, host::State};
use katana_language_editor::editing::{EditTransaction, EditingError};

impl State {
    pub(super) fn prepare_format(&mut self) -> Result<(), HostError> {
        if self.snapshot.is_read_only() {
            return Err(EditingError::ReadOnly.into());
        }
        if !self.storage.is_markdown_file() {
            return Err(HostError::UnsupportedEvent);
        }

        let defaults = FormatSettings::bundled();
        let settings = self.format_settings.as_ref().unwrap_or(&defaults);
        let preparation = settings.prepare(&self.snapshot)?;
        if preparation.kind != FormatPreparationKind::Changed {
            return Ok(());
        }
        let formatted = preparation
            .candidate_for(&self.snapshot)?
            .ok_or(EditingError::PreimageMismatch)?;
        let transaction =
            EditTransaction::new(&self.snapshot, formatted.text(), formatted.selection())?;
        self.apply_transaction(transaction)?;
        self.prepare_save()
    }
}
