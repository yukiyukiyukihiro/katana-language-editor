use super::{TestResult, TextDocumentRegistry, same_host};
use crate::text_document_registry::tests::explicit_text;
use crate::{DocumentState, FunctionalEditorHost};
use std::{fs, path::PathBuf};

pub(super) struct Checkpoint {
    active: Option<usize>,
    active_path: Option<PathBuf>,
    active_host: Option<FunctionalEditorHost>,
    documents: Vec<RetainedDocument>,
    recently_closed: Vec<(PathBuf, bool)>,
}

struct RetainedDocument {
    path: PathBuf,
    host: FunctionalEditorHost,
    state: DocumentState,
    bytes: Vec<u8>,
    is_pinned: bool,
}

impl Checkpoint {
    pub(super) fn capture(registry: &TextDocumentRegistry) -> TestResult<Self> {
        let documents = registry
            .records
            .iter()
            .map(|record| {
                Ok(RetainedDocument {
                    path: record.raw_path.clone(),
                    host: explicit_text(record)?.clone(),
                    state: explicit_text(record)?.state(),
                    bytes: fs::read(&record.raw_path)?,
                    is_pinned: record.is_pinned,
                })
            })
            .collect::<TestResult<Vec<_>>>()?;
        Ok(Self {
            active: registry.active,
            active_path: registry.active_path().map(PathBuf::from),
            active_host: registry.active_host().cloned(),
            documents,
            recently_closed: registry.recently_closed.clone().into(),
        })
    }

    pub(super) fn assert_registry_unchanged(&self, registry: &TextDocumentRegistry) -> TestResult {
        assert_eq!(registry.active, self.active);
        assert_eq!(registry.active_path(), self.active_path.as_deref());
        match (&self.active_host, registry.active_host()) {
            (Some(expected), Some(actual)) => assert!(same_host(expected, actual)),
            (None, None) => (),
            _ => return Err("active host changed".into()),
        }
        self.assert_documents_unchanged(registry)?;
        Ok(())
    }

    pub(super) fn assert_documents_unchanged(&self, registry: &TextDocumentRegistry) -> TestResult {
        assert_eq!(registry.open_count(), self.documents.len());
        assert_eq!(
            registry.paths().collect::<Vec<_>>(),
            self.documents
                .iter()
                .map(|item| item.path.as_path())
                .collect::<Vec<_>>()
        );
        for (actual, expected) in registry.records.iter().zip(&self.documents) {
            assert!(same_host(explicit_text(actual)?, &expected.host));
            assert_eq!(explicit_text(actual)?.state(), expected.state);
            assert_eq!(actual.raw_path.as_os_str(), expected.path.as_os_str());
            assert_eq!(actual.is_pinned, expected.is_pinned);
        }
        self.assert_queue_unchanged(registry);
        Ok(())
    }

    pub(super) fn assert_queue_unchanged(&self, registry: &TextDocumentRegistry) {
        let actual = registry
            .recently_closed()
            .map(|(path, pin)| (path.as_os_str(), pin))
            .collect::<Vec<_>>();
        let expected = self
            .recently_closed
            .iter()
            .map(|(path, pin)| (path.as_os_str(), *pin))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }

    pub(super) fn assert_retained_content(&self, registry: &TextDocumentRegistry) -> TestResult {
        for expected in &self.documents {
            assert_eq!(expected.host.state(), expected.state);
            assert_eq!(fs::read(&expected.path)?, expected.bytes);
            if let Some(actual) = registry
                .records
                .iter()
                .find(|record| record.raw_path.as_os_str() == expected.path.as_os_str())
            {
                assert!(same_host(explicit_text(actual)?, &expected.host));
                assert_eq!(explicit_text(actual)?.state(), expected.state);
            }
        }
        Ok(())
    }

    pub(super) fn assert_unchanged(&self, registry: &TextDocumentRegistry) -> TestResult {
        self.assert_registry_unchanged(registry)?;
        for document in &self.documents {
            assert_eq!(fs::read(&document.path)?, document.bytes);
        }
        Ok(())
    }
}
