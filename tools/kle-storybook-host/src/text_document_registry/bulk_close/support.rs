use super::{TestResult, TextDocumentRegistry, same_host, write};
use crate::text_document_registry::tests::explicit_text;
use crate::{Activation, DocumentState, FunctionalEditorHost};
use std::{path::Path, path::PathBuf, rc::Rc};

const LAST_DOCUMENT_SLOT: usize = 3;

pub(super) const NAMES: &[&str] = &["A", "B", "C", "D"];
pub(super) const LONG_NAMES: &[&str] = &[
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N",
];
pub(super) const ACTIVES: [Option<usize>; 7] = [
    None,
    Some(0),
    Some(1),
    Some(2),
    Some(3),
    Some(4),
    Some(usize::MAX),
];

#[derive(Clone, Copy, Debug)]
pub(super) enum Operation {
    Other,
    All,
    Right,
    Left,
}

pub(super) const REMOVALS: [(Operation, usize); 4] = [
    (Operation::Other, 0),
    (Operation::All, 0),
    (Operation::Right, 0),
    (Operation::Left, usize::MAX),
];

impl Operation {
    pub(super) fn apply(self, registry: &mut TextDocumentRegistry, index: usize) {
        match self {
            Self::Other => registry.close_other_text(index),
            Self::All => registry.close_all_text(),
            Self::Right => registry.close_right_text(index),
            Self::Left => registry.close_left_text(index),
        }
    }
}

pub(super) struct Saved {
    pub(super) path: PathBuf,
    pub(super) host: FunctionalEditorHost,
    pub(super) state: DocumentState,
    pub(super) pinned: bool,
}

pub(super) fn loaded(
    root: &Path,
    names: &[&str],
    readonly: &[usize],
) -> TestResult<TextDocumentRegistry> {
    let mut registry = TextDocumentRegistry::new();
    for (slot, name) in names.iter().enumerate() {
        let path = write(root, name, name.as_bytes())?;
        assert_eq!(
            registry.activate_text(&path, readonly.contains(&slot))?,
            Activation::Opened
        );
    }
    Ok(registry)
}

pub(super) fn set_pins(registry: &mut TextDocumentRegistry, pins: u8) {
    for (slot, record) in registry.records.iter_mut().enumerate() {
        record.is_pinned = pins & (1 << slot) != 0;
    }
}

pub(super) fn capture(registry: &TextDocumentRegistry) -> TestResult<Vec<Saved>> {
    registry
        .records
        .iter()
        .map(|record| {
            Ok(Saved {
                path: record.raw_path.clone(),
                host: explicit_text(record)?.clone(),
                state: explicit_text(record)?.state(),
                pinned: record.is_pinned,
            })
        })
        .collect()
}

pub(super) fn assert_layout(
    registry: &TextDocumentRegistry,
    before: &[Saved],
    slots: &[usize],
    active: Option<usize>,
) -> TestResult {
    assert_eq!(registry.active, active);
    assert_records(registry, before, slots)?;
    Ok(())
}

pub(super) fn assert_records(
    registry: &TextDocumentRegistry,
    before: &[Saved],
    slots: &[usize],
) -> TestResult {
    assert_eq!(registry.open_count(), slots.len());
    for (record, slot) in registry.records.iter().zip(slots) {
        let expected = &before[*slot];
        assert_eq!(record.raw_path.as_os_str(), expected.path.as_os_str());
        assert_eq!(record.is_pinned, expected.pinned);
        assert_all_rc(explicit_text(record)?, &expected.host);
        assert_eq!(explicit_text(record)?.state(), expected.state);
    }
    assert_external(before);
    Ok(())
}

pub(super) fn assert_external(before: &[Saved]) {
    for item in before {
        assert_eq!(item.host.state(), item.state);
    }
}

pub(super) fn assert_all_rc(left: &FunctionalEditorHost, right: &FunctionalEditorHost) {
    assert!(same_host(left, right));
    assert!(Rc::ptr_eq(
        &left.effect_error_slot(),
        &right.effect_error_slot()
    ));
}

pub(super) fn assert_active_slot(
    registry: &TextDocumentRegistry,
    before: &[Saved],
    slot: usize,
) -> TestResult {
    let index = registry.active.ok_or("active index missing")?;
    let actual = registry.records.get(index).ok_or("active index invalid")?;
    assert_all_rc(explicit_text(actual)?, &before[slot].host);
    assert_eq!(actual.raw_path.as_os_str(), before[slot].path.as_os_str());
    Ok(())
}

pub(super) fn assert_queue(registry: &TextDocumentRegistry, expected: &[(PathBuf, bool)]) {
    let actual = registry
        .recently_closed()
        .map(|(path, pin)| (path.as_os_str(), pin))
        .collect::<Vec<_>>();
    let expected = expected
        .iter()
        .map(|(path, pin)| (path.as_os_str(), *pin))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

pub(super) fn closed_slots(before: &[Saved], slots: &[usize]) -> Vec<(PathBuf, bool)> {
    slots
        .iter()
        .map(|slot| (before[*slot].path.clone(), false))
        .collect()
}

pub(super) fn mask_slots(mask: u8) -> Vec<usize> {
    [0, 1, 2, LAST_DOCUMENT_SLOT]
        .into_iter()
        .filter(|slot| mask & (1 << *slot) != 0)
        .collect()
}
