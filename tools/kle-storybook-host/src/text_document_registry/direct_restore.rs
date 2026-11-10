use super::TextDocumentRegistry;
use std::path::{Path, PathBuf};

impl TextDocumentRegistry {
    pub(crate) fn take_direct_restore(&mut self) -> Option<(PathBuf, bool)> {
        self.pop_recently_closed()
    }

    pub(crate) fn finish_direct_restore(&mut self, path: &Path, saved_pin: bool) {
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.raw_path == path)
        {
            record.is_pinned = saved_pin;
        }
        self.sort_and_preserve_active();
    }
}
