use super::TextTabGroups;
use std::path::Path;

impl TextTabGroups {
    pub fn replace_member_paths(&mut self, previous: &Path, next: &Path) {
        let previous = previous.to_string_lossy();
        let next = next.to_string_lossy().into_owned();
        for group in &mut self.groups {
            for member in &mut group.members {
                if member.as_str() == previous.as_ref() {
                    *member = next.clone();
                }
            }
        }
    }
}
