#[path = "restore_capture.rs"]
mod restore_comparison;

use super::captured_host::Loaded;
use super::{PathBuf, RecordContent, TestResult, TextDocumentRegistry};

enum Content {
    Unloaded,
    Text(Box<Loaded>),
}

struct Slot {
    path: PathBuf,
    pin: bool,
    content: Content,
}

pub(super) struct Capture {
    slots: Vec<Slot>,
    active: Option<usize>,
    recent: Vec<(PathBuf, bool)>,
}

impl Capture {
    pub(super) fn new(registry: &TextDocumentRegistry) -> Self {
        let slots = registry
            .records
            .iter()
            .map(|record| Slot {
                path: record.raw_path.clone(),
                pin: record.is_pinned,
                content: match &record.content {
                    RecordContent::Unloaded => Content::Unloaded,
                    RecordContent::Text(host) => Content::Text(Box::new(Loaded::new(host))),
                },
            })
            .collect();
        Self {
            slots,
            active: registry.active,
            recent: registry.recently_closed.clone().into(),
        }
    }

    pub(super) fn unchanged(&self, registry: &TextDocumentRegistry) -> TestResult {
        let slots = (0..self.slots.len()).collect::<Vec<_>>();
        let pins = self.slots.iter().map(|slot| slot.pin).collect::<Vec<_>>();
        self.layout(registry, &slots, &pins, self.active)?;
        self.recent(registry, &self.recent);
        Ok(())
    }

    pub(super) fn layout(
        &self,
        registry: &TextDocumentRegistry,
        slots: &[usize],
        pins: &[bool],
        active: Option<usize>,
    ) -> TestResult {
        self.compare_layout(registry, slots, pins, active, None)
    }

    pub(super) fn restored(
        &self,
        registry: &TextDocumentRegistry,
        saved_pin: bool,
        success: bool,
    ) -> TestResult {
        self.compare_restored(registry, saved_pin, success)
    }

    pub(super) fn recent(&self, registry: &TextDocumentRegistry, expected: &[(PathBuf, bool)]) {
        let actual = registry
            .recently_closed
            .iter()
            .map(|(path, pin)| (path.as_os_str(), *pin))
            .collect::<Vec<_>>();
        let expected = expected
            .iter()
            .map(|(path, pin)| (path.as_os_str(), *pin))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }

    pub(super) fn external(&self) -> TestResult {
        for slot in &self.slots {
            match &slot.content {
                Content::Unloaded => (),
                Content::Text(loaded) => loaded.unchanged(&loaded.host)?,
            }
        }
        Ok(())
    }
}

impl Capture {
    pub(super) fn queue_unchanged(&self, registry: &TextDocumentRegistry) {
        self.recent(registry, &self.recent);
    }

    pub(super) fn materialized(
        &self,
        registry: &TextDocumentRegistry,
        changed: usize,
    ) -> TestResult {
        assert_eq!(registry.records.len(), self.slots.len());
        for (index, saved) in self.slots.iter().enumerate() {
            let record = &registry.records[index];
            assert_eq!(record.raw_path.as_os_str(), saved.path.as_os_str());
            assert_eq!(record.is_pinned, saved.pin);
            if index == changed {
                assert!(matches!(saved.content, Content::Unloaded));
                super::explicit_text(record)?;
            } else {
                same_payload(saved, record)?;
            }
        }
        self.queue_unchanged(registry);
        self.external()
    }
}

fn same_payload(saved: &Slot, record: &crate::text_document_registry::Record) -> TestResult {
    match (&saved.content, &record.content) {
        (Content::Unloaded, RecordContent::Unloaded) => Ok(()),
        (Content::Text(before), RecordContent::Text(host)) => before.unchanged(host),
        (Content::Unloaded, RecordContent::Text(host)) => {
            Err(format!("unrelated load: {:?}", host.state()).into())
        }
        (Content::Text(before), RecordContent::Unloaded) => {
            Err(format!("unrelated host lost: {:?}", before.host.state()).into())
        }
    }
}
