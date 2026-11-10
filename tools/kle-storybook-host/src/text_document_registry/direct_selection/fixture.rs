use super::super::{Record, RecordContent, TextDocumentRegistry};
use crate::FunctionalEditorHost;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub(crate) enum Payload {
    Unloaded,
    Text(FunctionalEditorHost),
}

#[derive(Clone)]
pub(crate) struct Slot {
    pub(crate) path: PathBuf,
    pub(crate) pinned: bool,
    pub(crate) payload: Payload,
}

pub(crate) struct Layout {
    pub(crate) slots: Vec<Slot>,
    pub(crate) active: Option<usize>,
    pub(crate) recent: Vec<(PathBuf, bool)>,
}

pub(crate) struct Records;

impl Records {
    pub(crate) fn capture(registry: &TextDocumentRegistry) -> Layout {
        let slots = registry
            .records
            .iter()
            .map(|record| Slot {
                path: record.raw_path.clone(),
                pinned: record.is_pinned,
                payload: match &record.content {
                    RecordContent::Unloaded => Payload::Unloaded,
                    RecordContent::Text(host) => Payload::Text(host.clone()),
                },
            })
            .collect();
        Layout {
            slots,
            active: registry.active,
            recent: registry.recently_closed.iter().cloned().collect(),
        }
    }

    pub(crate) fn push(
        registry: &mut TextDocumentRegistry,
        path: &Path,
        pinned: bool,
        payload: Payload,
    ) {
        let content = match payload {
            Payload::Unloaded => RecordContent::Unloaded,
            Payload::Text(host) => RecordContent::Text(host),
        };
        registry
            .records
            .push(Record::new(path.to_owned(), content, pinned));
    }

    pub(crate) fn active(registry: &mut TextDocumentRegistry, active: Option<usize>) {
        registry.active = active;
    }

    pub(crate) fn recent(registry: &mut TextDocumentRegistry, path: &Path, pinned: bool) {
        registry
            .recently_closed
            .push_back((path.to_owned(), pinned));
    }
}
