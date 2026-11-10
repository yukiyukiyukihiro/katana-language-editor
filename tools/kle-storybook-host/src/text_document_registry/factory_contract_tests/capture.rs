use super::{fs_capture::Tree, host_capture::Loaded};
use crate::text_document_registry::tests::TestResult;
use crate::text_document_registry::text_host_factory::TextHostFactory;
use crate::text_document_registry::{Record, RecordContent, TextDocumentRegistry};
use std::{
    ffi::OsString,
    mem::{Discriminant, discriminant},
    path::Path,
};

struct Slot {
    raw_path: OsString,
    pinned: bool,
    loaded: Option<Loaded>,
}

pub(super) struct Capture {
    slots: Vec<Slot>,
    active: Option<usize>,
    recent: Vec<(OsString, bool)>,
    factory: Discriminant<TextHostFactory>,
    disk: Tree,
}

impl Capture {
    pub(super) fn new(registry: &TextDocumentRegistry, root: &Path) -> TestResult<Self> {
        let slots = registry
            .records
            .iter()
            .map(Slot::new)
            .collect::<TestResult<Vec<_>>>()?;
        Ok(Self {
            slots,
            active: registry.active,
            recent: recent(registry),
            factory: discriminant(&registry.host_factory),
            disk: Tree::capture(root)?,
        })
    }

    pub(super) fn unchanged(&self, registry: &TextDocumentRegistry) -> TestResult {
        assert_eq!(registry.records.len(), self.slots.len());
        assert_eq!(registry.active, self.active);
        assert_eq!(recent(registry), self.recent);
        assert_eq!(discriminant(&registry.host_factory), self.factory);
        for (saved, actual) in self.slots.iter().zip(&registry.records) {
            saved.unchanged(actual)?;
        }
        self.disk.unchanged()
    }
}

impl Slot {
    fn new(record: &Record) -> TestResult<Self> {
        let loaded = match &record.content {
            RecordContent::Unloaded => None,
            RecordContent::Text(host) => Some(Loaded::new(host)?),
        };
        Ok(Self {
            raw_path: record.raw_path.as_os_str().to_owned(),
            pinned: record.is_pinned,
            loaded,
        })
    }

    fn unchanged(&self, record: &Record) -> TestResult {
        assert_eq!(record.raw_path.as_os_str(), self.raw_path.as_os_str());
        assert_eq!(record.is_pinned, self.pinned);
        match (&self.loaded, &record.content) {
            (None, RecordContent::Unloaded) => Ok(()),
            (Some(saved), RecordContent::Text(host)) => saved.unchanged(host),
            _ => Err("record content or placeholder changed".into()),
        }
    }
}

fn recent(registry: &TextDocumentRegistry) -> Vec<(OsString, bool)> {
    registry
        .recently_closed
        .iter()
        .map(|(path, pinned)| (path.as_os_str().to_owned(), *pinned))
        .collect()
}
