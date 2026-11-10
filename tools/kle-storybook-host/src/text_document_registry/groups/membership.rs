use super::TextTabGroups;
use std::path::Path;

impl TextTabGroups {
    pub fn remove_member(&mut self, path: &Path) {
        let member = path.to_string_lossy();
        for group in &mut self.groups {
            group
                .members
                .retain(|candidate| candidate.as_str() != member.as_ref());
        }
        self.groups.retain(|group| !group.members.is_empty());
    }

    pub fn ungroup(&mut self, id: &str) {
        self.groups.retain(|group| group.id != id);
    }
}
