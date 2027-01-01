use super::super::{TestResult, TextDocumentRegistry, edit, history, same_host};
use crate::text_document_registry::tests::explicit_text;
use crate::{DocumentState, FunctionalEditorHost};
use katana_language_editor::editing::ByteSelection;
use std::{fs, path::PathBuf};

const EDITED_SELECTION: ByteSelection = ByteSelection::new(5, 2);
const LATER_SELECTION: ByteSelection = ByteSelection::new(4, 1);

pub(super) struct Retained {
    path: PathBuf,
    host: FunctionalEditorHost,
    state: DocumentState,
    bytes: Vec<u8>,
    pinned: bool,
}

impl Retained {
    pub(super) fn capture(registry: &TextDocumentRegistry) -> TestResult<Vec<Self>> {
        registry
            .records
            .iter()
            .map(|record| {
                Ok(Self {
                    path: record.raw_path.clone(),
                    host: explicit_text(record)?.clone(),
                    state: explicit_text(record)?.state(),
                    bytes: fs::read(&record.raw_path)?,
                    pinned: record.is_pinned,
                })
            })
            .collect()
    }

    pub(super) fn assert_content(&self, registry: &TextDocumentRegistry) -> TestResult {
        let record = registry
            .records
            .iter()
            .find(|record| record.raw_path.as_os_str() == self.path.as_os_str())
            .ok_or("retained record disappeared")?;
        assert!(same_host(explicit_text(record)?, &self.host));
        assert_eq!(explicit_text(record)?.state(), self.state);
        assert_eq!(self.host.state(), self.state);
        assert_eq!(fs::read(&self.path)?, self.bytes);
        Ok(())
    }

    pub(super) fn assert_layout(items: &[Self], registry: &TextDocumentRegistry) -> TestResult {
        assert_eq!(registry.open_count(), items.len());
        for (record, expected) in registry.records.iter().zip(items) {
            assert_eq!(record.raw_path.as_os_str(), expected.path.as_os_str());
            assert_eq!(record.is_pinned, expected.pinned);
            expected.assert_content(registry)?;
        }
        Ok(())
    }
}

pub(super) fn edited_history(host: &FunctionalEditorHost) -> TestResult {
    edit(host, "edited", EDITED_SELECTION)?;
    edit(host, "later", LATER_SELECTION)?;
    history(host, false)?;
    let state = host.state();
    assert!(state.dirty);
    assert_eq!(state.selection, EDITED_SELECTION);
    assert!(state.undo_len > 0);
    assert!(state.redo_len > 0);
    Ok(())
}

pub(super) fn assert_fresh(host: &FunctionalEditorHost, text: &str, read_only: bool) {
    let state = host.state();
    assert_eq!(state.text, text);
    assert_eq!(state.read_only, read_only);
    assert!(!state.dirty);
    assert_eq!(state.revision, 1);
    assert_eq!(state.selection, ByteSelection::new(text.len(), text.len()));
    assert_eq!((state.undo_len, state.redo_len), (0, 0));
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
