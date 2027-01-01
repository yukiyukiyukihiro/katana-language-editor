use super::TextDocumentRegistry;
use super::tests::{TestResult, explicit_text};
use crate::FunctionalEditorHost;

pub(crate) struct RegisteredHosts;

impl RegisteredHosts {
    pub(crate) fn capture(
        registry: &TextDocumentRegistry,
    ) -> TestResult<Vec<FunctionalEditorHost>> {
        registry
            .records
            .iter()
            .map(|record| Ok(explicit_text(record)?.clone()))
            .collect()
    }
}
