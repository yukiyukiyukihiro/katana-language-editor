use super::TextTabGroups;
use crate::TextDocumentRegistry;
use std::collections::HashSet;

impl TextTabGroups {
    pub fn cleanup_empty_groups(&mut self, registry: &TextDocumentRegistry) {
        let open: HashSet<String> = registry
            .records
            .iter()
            .map(|record| record.raw_path.to_string_lossy().into_owned())
            .collect();
        for group in &mut self.groups {
            group.members.retain(|member| open.contains(member));
        }
        self.groups.retain(|group| !group.members.is_empty());
    }
}
