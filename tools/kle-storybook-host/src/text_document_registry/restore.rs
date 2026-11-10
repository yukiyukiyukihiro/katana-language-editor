use super::{Activation, TextDocumentRegistry, TextRestoreError};

impl TextDocumentRegistry {
    pub fn restore_last_text(
        &mut self,
        read_only: bool,
    ) -> Result<Option<Activation>, TextRestoreError> {
        let Some((path, pinned)) = self.pop_recently_closed() else {
            return Ok(None);
        };
        let activation = match self.activate_text(&path, read_only) {
            Ok(activation) => activation,
            Err(source) => {
                self.sort_and_preserve_active();
                return Err(TextRestoreError {
                    attempted_path: path,
                    source,
                });
            }
        };
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.raw_path == path)
        {
            record.is_pinned = pinned;
        }
        self.sort_and_preserve_active();
        Ok(Some(activation))
    }
}
