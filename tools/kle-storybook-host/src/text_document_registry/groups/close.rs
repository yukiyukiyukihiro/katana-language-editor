use super::TextTabGroups;
use crate::TextDocumentRegistry;

impl TextTabGroups {
    pub fn close_group(&mut self, id: &str, registry: &mut TextDocumentRegistry) {
        let members = self
            .groups
            .iter()
            .find(|group| group.id == id)
            .map(|group| group.members.clone());
        let Some(members) = members else { return };
        if members.is_empty() {
            self.ungroup(id);
            return;
        }
        close_members(&members, registry);
        self.ungroup(id);
    }
}

fn close_members(members: &[String], registry: &mut TextDocumentRegistry) {
    let old_active_path = registry
        .active
        .and_then(|index| registry.records.get(index))
        .map(|record| record.raw_path.clone());
    let records = std::mem::take(&mut registry.records);
    let mut retained = Vec::with_capacity(records.len());
    for record in records {
        let member = record.raw_path.to_string_lossy();
        if members
            .iter()
            .any(|candidate| candidate.as_str() == member.as_ref())
        {
            registry.push_recently_closed(record.raw_path.clone(), record.is_pinned);
        } else {
            retained.push(record);
        }
    }
    registry.records = retained;
    registry.active = choose_active(old_active_path.as_deref(), &registry.records);
}

fn choose_active(
    old_path: Option<&std::path::Path>,
    records: &[super::super::Record],
) -> Option<usize> {
    old_path
        .and_then(|path| records.iter().position(|record| record.raw_path == path))
        .or_else(|| (!records.is_empty()).then(|| records.len() - 1))
}
