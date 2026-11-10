use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::TestResult;
use crate::{FunctionalEditorHost, TextDocumentRegistry};
use std::{fs, path::Path, path::PathBuf};

pub(in super::super) fn run_non_utf8_snapshot_case(root: &Path) -> TestResult {
    use std::os::unix::ffi::OsStringExt;
    fs::write(root.join("real.md"), "real")?;
    let path = PathBuf::from(std::ffi::OsString::from_vec(vec![b'x', 0xff]));
    let mut registry = TextDocumentRegistry::new();
    registry
        .records
        .push(crate::text_document_registry::Record::new(
            path.clone(),
            RecordContent::Text(FunctionalEditorHost::with_file(
                &root.join("real.md"),
                false,
            )?),
            true,
        ));
    registry.active = Some(9);
    let snapshot = registry.persistent_snapshot();
    assert_eq!(snapshot.raw_active_index, Some(9));
    assert_eq!(snapshot.documents[0].raw_path, path);
    assert!(snapshot.documents[0].pinned);
    registry.active = None;
    assert_eq!(registry.persistent_snapshot().raw_active_index, None);
    Ok(())
}
