use super::view::WorkspaceDocumentView;
use crate::TextTabGroup;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceTabEntry {
    GroupHeader {
        group_index: usize,
    },
    Document {
        document_index: usize,
        group_index: Option<usize>,
    },
}

pub(super) fn derive_tab_order(
    documents: &[WorkspaceDocumentView],
    groups: &[TextTabGroup],
) -> Vec<WorkspaceTabEntry> {
    let mut entries = Vec::new();
    push_pinned(documents, &mut entries);
    push_groups(documents, groups, &mut entries);
    push_ungrouped(documents, groups, &mut entries);
    entries
}

fn push_pinned(documents: &[WorkspaceDocumentView], entries: &mut Vec<WorkspaceTabEntry>) {
    for (document_index, document) in documents.iter().enumerate() {
        if document.pinned {
            entries.push(WorkspaceTabEntry::Document {
                document_index,
                group_index: None,
            });
        }
    }
}

fn push_groups(
    documents: &[WorkspaceDocumentView],
    groups: &[TextTabGroup],
    entries: &mut Vec<WorkspaceTabEntry>,
) {
    for (group_index, group) in groups.iter().enumerate() {
        entries.push(WorkspaceTabEntry::GroupHeader { group_index });
        for (document_index, document) in documents.iter().enumerate() {
            if !document.pinned && is_member(document, group) {
                entries.push(WorkspaceTabEntry::Document {
                    document_index,
                    group_index: Some(group_index),
                });
            }
        }
    }
}

fn push_ungrouped(
    documents: &[WorkspaceDocumentView],
    groups: &[TextTabGroup],
    entries: &mut Vec<WorkspaceTabEntry>,
) {
    for (document_index, document) in documents.iter().enumerate() {
        if !document.pinned && !groups.iter().any(|group| is_member(document, group)) {
            entries.push(WorkspaceTabEntry::Document {
                document_index,
                group_index: None,
            });
        }
    }
}

fn is_member(document: &WorkspaceDocumentView, group: &TextTabGroup) -> bool {
    let path = document.path.display().to_string();
    group.members.iter().any(|member| member == &path)
}

#[cfg(test)]
#[path = "tab_order_tests.rs"]
mod tests;
