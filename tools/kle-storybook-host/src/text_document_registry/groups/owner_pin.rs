use super::TextTabGroups;
use crate::TextDocumentRegistry;
use std::path::Path;

impl TextTabGroups {
    pub(crate) fn owner_remove_pinned_member(&mut self, path: &Path) {
        let raw = path.to_string_lossy();
        for group in &mut self.groups {
            group.members.retain(|member| member != raw.as_ref());
        }
    }
}

impl TextDocumentRegistry {
    pub(crate) fn owner_toggle_pin(
        &mut self,
        index: usize,
        groups: &mut TextTabGroups,
    ) -> Option<bool> {
        let record = self.records.get_mut(index)?;
        record.is_pinned = !record.is_pinned;
        let pinned = record.is_pinned;
        if pinned {
            groups.owner_remove_pinned_member(&record.raw_path);
        }
        self.sort_and_preserve_active();
        Some(pinned)
    }
}
