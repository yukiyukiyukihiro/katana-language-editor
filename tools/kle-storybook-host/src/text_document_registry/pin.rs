use super::TextDocumentRegistry;
use std::path::Path;
impl TextDocumentRegistry {
    pub fn is_pinned(&self, index: usize) -> Option<bool> {
        self.records.get(index).map(|record| record.is_pinned)
    }

    pub fn toggle_pin(&mut self, index: usize) -> Option<bool> {
        let record = self.records.get_mut(index)?;
        record.is_pinned = !record.is_pinned;
        let is_pinned = record.is_pinned;
        self.sort_and_preserve_active();
        Some(is_pinned)
    }

    pub(super) fn sort_and_preserve_active(&mut self) {
        let active_path = self.active_path().map(Path::to_path_buf);
        self.records.sort_by_key(|record| !record.is_pinned);
        if let Some(path) = active_path
            && let Some(index) = self
                .records
                .iter()
                .position(|record| record.raw_path == path)
        {
            self.active = Some(index);
        }
    }
}
