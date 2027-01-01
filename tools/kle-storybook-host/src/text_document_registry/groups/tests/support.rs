use crate::text_document_registry::tests::TestResult;
use crate::text_document_registry::tests::explicit_text;
use crate::{DocumentState, FunctionalEditorHost, TextDocumentRegistry};
use std::{cell::RefCell, path::PathBuf, rc::Rc};

pub(super) struct Saved {
    path: PathBuf,
    host: FunctionalEditorHost,
    effect: Rc<RefCell<Option<String>>>,
    value: Option<String>,
    state: DocumentState,
    pinned: bool,
}

pub(super) fn capture(registry: &TextDocumentRegistry) -> TestResult<Vec<Saved>> {
    registry
        .records
        .iter()
        .map(|record| {
            Ok(Saved {
                path: record.raw_path.clone(),
                host: explicit_text(record)?.clone(),
                effect: explicit_text(record)?.effect_error_slot(),
                value: explicit_text(record)?.last_effect_error(),
                state: explicit_text(record)?.state(),
                pinned: record.is_pinned,
            })
        })
        .collect()
}

pub(super) fn assert_external(saved: &[Saved]) {
    for item in saved {
        assert!(Rc::ptr_eq(&item.effect, &item.host.effect_error_slot()));
        assert_eq!(item.host.state(), item.state);
        assert_eq!(item.host.last_effect_error(), item.value);
    }
}

pub(super) fn assert_layout(
    registry: &TextDocumentRegistry,
    saved: &[Saved],
    slots: &[usize],
    active: Option<usize>,
) -> TestResult {
    assert_eq!(registry.active, active);
    assert_eq!(registry.open_count(), slots.len());
    for (record, slot) in registry.records.iter().zip(slots) {
        let item = &saved[*slot];
        assert!(Rc::ptr_eq(
            &explicit_text(record)?.shared(),
            &item.host.shared()
        ));
        assert!(Rc::ptr_eq(
            &explicit_text(record)?.effect_error_slot(),
            &item.effect
        ));
        assert_eq!(record.raw_path.as_os_str(), item.path.as_os_str());
        assert_eq!(record.is_pinned, item.pinned);
        assert_eq!(explicit_text(record)?.state(), item.state);
        assert_eq!(explicit_text(record)?.last_effect_error(), item.value);
    }
    assert_external(saved);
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

pub(super) fn readonly(host: &FunctionalEditorHost) -> TestResult {
    use crate::HostError;
    use crate::text_document_registry::tests::edit;
    use katana_language_editor::editing::{ByteSelection, EditingError};
    let before = host.state();
    assert!(before.read_only);
    let error = edit(host, "blocked", ByteSelection::new(0, 0))
        .err()
        .ok_or("readonly edit succeeded")?;
    assert!(matches!(error, HostError::Editing(EditingError::ReadOnly)));
    assert_eq!(host.state(), before);
    Ok(())
}
