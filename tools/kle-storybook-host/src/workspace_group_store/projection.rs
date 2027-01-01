use super::WorkspaceSaveInput;
use super::wire::{WorkspaceTabEntry, WorkspaceTabSessionV2};
use crate::TextTabGroups;
use crate::text_document_registry::{PersistentDocument, RegistryPersistentSnapshot};

pub(super) fn session(
    snapshot: &RegistryPersistentSnapshot,
    groups: &TextTabGroups,
    workspace: &WorkspaceSaveInput,
) -> WorkspaceTabSessionV2 {
    let active_path = snapshot
        .raw_active_index
        .and_then(|index| snapshot.documents.get(index))
        .map(|document| document.raw_path.display().to_string());
    WorkspaceTabSessionV2 {
        version: 2,
        tabs: snapshot.documents.iter().filter_map(entry).collect(),
        active_path,
        expanded_directories: workspace
            .expanded_directories
            .iter()
            .map(|path| path.display().to_string())
            .collect(),
        groups: groups.groups().to_vec(),
    }
}

fn entry(document: &PersistentDocument) -> Option<WorkspaceTabEntry> {
    let path = document.raw_path.display().to_string();
    (!path.starts_with("Katana://")).then_some(WorkspaceTabEntry {
        path,
        pinned: document.pinned,
    })
}
