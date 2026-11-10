use super::super::{TestResult, TextDocumentRegistry, with_fs};
use crate::text_document_registry::TextTabGroups;
use std::path::{Path, PathBuf};

const DOCUMENT_COUNT: usize = 3;
type OpenDocuments = (
    TextDocumentRegistry,
    [PathBuf; DOCUMENT_COUNT],
    Vec<uuid::Uuid>,
);

#[test]
fn pin_and_reorder_preserve_record_identity() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths, identities) = open_three_documents(root)?;
        assert_eq!(registry.toggle_pin(2), Some(true));
        assert_identities(&registry, &paths, &identities)?;
        let mut groups = TextTabGroups::new(Vec::new());
        groups.reorder_document(&mut registry, 1, 2, None)?;
        assert_identities(&registry, &paths, &identities)
    })
}

fn open_three_documents(root: &Path) -> TestResult<OpenDocuments> {
    let paths = [
        super::super::write(root, "first.md", b"first")?,
        super::super::write(root, "second.md", b"second")?,
        super::super::write(root, "third.md", b"third")?,
    ];
    let mut registry = TextDocumentRegistry::new();
    for path in &paths {
        registry.activate_text(path, false)?;
    }
    let identities = paths
        .iter()
        .map(|path| identity_for(&registry, path))
        .collect::<Option<Vec<_>>>()
        .ok_or("identity fixture lost a required document")?;
    Ok((registry, paths, identities))
}

fn identity_for(registry: &TextDocumentRegistry, path: &Path) -> Option<uuid::Uuid> {
    registry
        .records
        .iter()
        .find(|record| record.raw_path == path)
        .map(|record| record.identity)
}

fn assert_identities(
    registry: &TextDocumentRegistry,
    paths: &[PathBuf; DOCUMENT_COUNT],
    identities: &[uuid::Uuid],
) -> TestResult {
    for (path, identity) in paths.iter().zip(identities.iter().copied()) {
        assert_eq!(identity_for(registry, path), Some(identity));
    }
    Ok(())
}
