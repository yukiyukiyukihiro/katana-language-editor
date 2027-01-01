use super::TextTabGroups;
use crate::TextDocumentRegistry;

impl TextTabGroups {
    pub fn toggle_collapse(&mut self, id: &str, registry: &mut TextDocumentRegistry) {
        let Some(group) = self.groups.iter_mut().find(|group| group.id == id) else {
            return;
        };
        group.collapsed = !group.collapsed;
        if !group.collapsed {
            return;
        }
        adjust_active_for_collapse(group, registry);
    }
}

fn adjust_active_for_collapse(group: &super::TextTabGroup, registry: &mut TextDocumentRegistry) {
    let active = registry.active.unwrap_or(0);
    let Some(record) = registry.records.get(active) else {
        return;
    };
    let active_member = record.raw_path.to_string_lossy();
    if !group
        .members
        .iter()
        .any(|member| member.as_str() == active_member.as_ref())
    {
        return;
    }
    let next = registry.records.iter().position(|record| {
        !group
            .members
            .iter()
            .any(|member| member.as_str() == record.raw_path.to_string_lossy().as_ref())
    });
    registry.active = next;
}
