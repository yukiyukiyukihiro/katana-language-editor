use super::{PreparedTextGroupCreation, TextTabGroup, TextTabGroups};
use crate::text_document_registry::TextDocumentRegistry;
use std::path::PathBuf;

impl TextTabGroups {
    pub fn prepare_create(
        &mut self,
        id: String,
        name: String,
        color_hex: String,
        members: Vec<PathBuf>,
        registry: &mut TextDocumentRegistry,
    ) -> PreparedTextGroupCreation {
        let member_strings = member_strings(&members);
        remove_members(&mut self.groups, &member_strings);
        unpin_first(&members, registry);
        self.groups.retain(|group| !group.members.is_empty());
        self.groups.push(TextTabGroup {
            id: id.clone(),
            name,
            color_hex,
            collapsed: false,
            members: member_strings,
        });
        PreparedTextGroupCreation {
            group_id: id,
            to_open: unopened(&members, registry),
        }
    }

    pub fn prepare_add(
        &mut self,
        id: &str,
        members: Vec<PathBuf>,
        registry: &mut TextDocumentRegistry,
    ) -> Vec<PathBuf> {
        let member_strings = member_strings(&members);
        remove_members(&mut self.groups, &member_strings);
        unpin_first(&members, registry);
        if id != "demo"
            && let Some(index) = self.groups.iter().position(|group| group.id == id)
        {
            self.groups[index].members.extend(member_strings);
            self.groups
                .retain(|group| group.id == id || !group.members.is_empty());
        }
        unopened(&members, registry)
    }
}

fn member_strings(members: &[PathBuf]) -> Vec<String> {
    members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect()
}

fn unpin_first(members: &[PathBuf], registry: &mut TextDocumentRegistry) {
    for path in members {
        if let Some(record) = registry
            .records
            .iter_mut()
            .find(|record| record.raw_path == *path)
        {
            record.is_pinned = false;
        }
    }
}

fn unopened(members: &[PathBuf], registry: &TextDocumentRegistry) -> Vec<PathBuf> {
    members
        .iter()
        .filter(|path| {
            !registry
                .records
                .iter()
                .any(|record| record.raw_path == **path)
        })
        .cloned()
        .collect()
}

fn remove_members(groups: &mut [TextTabGroup], members: &[String]) {
    for group in groups {
        group
            .members
            .retain(|member| !members.iter().any(|candidate| candidate == member));
    }
}
