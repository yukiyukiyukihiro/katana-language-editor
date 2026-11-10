use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::{TestResult, explicit_text};
#[path = "preparation_disk.rs"]
mod disk;
#[path = "preparation_empty.rs"]
mod empty;
#[path = "preparation_identity.rs"]
mod identity;
#[path = "preparation_matrix.rs"]
mod matrix;
#[path = "preparation_paths.rs"]
mod paths;
#[path = "preparation_state.rs"]
mod state;

use crate::{
    DocumentState, FunctionalEditorHost, TextDocumentRegistry, TextTabGroup, TextTabGroups,
};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

struct SavedSlot {
    path: PathBuf,
    host: FunctionalEditorHost,
    effect: Rc<RefCell<Option<String>>>,
    value: Option<String>,
    state: DocumentState,
}

pub(super) struct SavedRegistry {
    slots: Vec<SavedSlot>,
    active: Option<usize>,
    queue: Vec<(PathBuf, bool)>,
}

impl SavedRegistry {
    pub(super) fn capture(registry: &TextDocumentRegistry) -> TestResult<Self> {
        let slots = registry
            .records
            .iter()
            .map(|record| {
                Ok(SavedSlot {
                    path: record.raw_path.clone(),
                    host: explicit_text(record)?.clone(),
                    effect: explicit_text(record)?.effect_error_slot(),
                    value: explicit_text(record)?.last_effect_error(),
                    state: explicit_text(record)?.state(),
                })
            })
            .collect::<TestResult<Vec<_>>>()?;
        Ok(Self {
            slots,
            active: registry.active,
            queue: registry.recently_closed.clone().into(),
        })
    }

    pub(super) fn assert_preserved(
        &self,
        registry: &TextDocumentRegistry,
        pins: &[bool],
    ) -> TestResult {
        assert_eq!(registry.active, self.active);
        assert_eq!(registry.records.len(), self.slots.len());
        assert_eq!(pins.len(), self.slots.len());
        for ((record, saved), pin) in registry.records.iter().zip(&self.slots).zip(pins) {
            assert_eq!(record.raw_path.as_os_str(), saved.path.as_os_str());
            assert_eq!(record.is_pinned, *pin);
            assert!(Rc::ptr_eq(
                &explicit_text(record)?.shared(),
                &saved.host.shared()
            ));
            assert!(Rc::ptr_eq(
                &explicit_text(record)?.effect_error_slot(),
                &saved.effect
            ));
            assert_eq!(explicit_text(record)?.state(), saved.state);
            assert_eq!(explicit_text(record)?.last_effect_error(), saved.value);
            assert_eq!(saved.host.state(), saved.state);
            assert_eq!(saved.host.last_effect_error(), saved.value);
        }
        assert_raw_queue(registry, &self.queue);
        Ok(())
    }
}

fn assert_raw_queue(registry: &TextDocumentRegistry, expected: &[(PathBuf, bool)]) {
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

fn assert_raw_paths(actual: &[PathBuf], expected: &[PathBuf]) {
    assert_eq!(
        actual.iter().map(|p| p.as_os_str()).collect::<Vec<_>>(),
        expected.iter().map(|p| p.as_os_str()).collect::<Vec<_>>()
    );
}

pub(super) fn value(
    id: &str,
    name: &str,
    color: &str,
    collapsed: bool,
    members: &[&str],
) -> TextTabGroup {
    TextTabGroup {
        id: id.to_owned(),
        name: name.to_owned(),
        color_hex: color.to_owned(),
        collapsed,
        members: members.iter().map(|s| (*s).to_owned()).collect(),
    }
}

fn initial() -> TextTabGroups {
    TextTabGroups::new(vec![
        value("g", "S1", "c1", true, &["A", "B", "A"]),
        value("g", "S2", "c2", false, &["A"]),
        value("demo", "D", "c3", true, &["A", "C"]),
        value("empty", "E", "c4", false, &[]),
        value("other", "O", "c5", true, &["C"]),
    ])
}

fn open_abc() -> crate::text_document_registry::tests::TestResult<TextDocumentRegistry> {
    let mut registry = TextDocumentRegistry::new();
    for (path, pin) in [("A", true), ("B", false), ("C", true)] {
        registry
            .records
            .push(crate::text_document_registry::Record::new(
                PathBuf::from(path),
                RecordContent::Text(FunctionalEditorHost::with_document(path, false)?),
                pin,
            ));
    }
    registry.active = Some(1);
    Ok(registry)
}

fn input() -> Vec<PathBuf> {
    ["A", "A", "X", "X"]
        .into_iter()
        .map(PathBuf::from)
        .collect()
}
