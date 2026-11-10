use super::super::{TestResult, TextDocumentRegistry, active, with_fs};
use crate::text_document_registry::{Record, RecordContent};
use std::fs;

#[test]
fn unloaded_record_identity_is_assigned_to_host_after_successful_materialization() -> TestResult {
    with_fs(|root| {
        let path = super::super::write(root, "unloaded.md", b"loaded")?;
        let mut registry = TextDocumentRegistry::new();
        let index = registry.append_unloaded(&path);
        let identity = registry.records[index].identity;
        assert!(matches!(
            &registry.records[index].content,
            RecordContent::Unloaded
        ));
        registry.activate_text(&path, false)?;
        let host = active(&registry)?;
        assert_eq!(registry.records[index].identity, identity);
        assert_eq!(host.document_identity, identity);
        Ok(())
    })
}

#[test]
fn records_assign_distinct_identities_without_changing_shared_document_state() -> TestResult {
    with_fs(|root| {
        let path = super::super::write(root, "shared.md", b"unchanged body")?;
        let host = crate::FunctionalEditorHost::with_file(&path, false)?;
        let original_identity = host.document_identity;
        let original_state = host.state();
        let original_shared = host.shared();
        let original_bytes = fs::read(&path)?;
        let first = Record::new(path.clone(), RecordContent::Text(host.clone()), false);
        let second = Record::new(path.clone(), RecordContent::Text(host.clone()), false);
        let first_host = super::super::explicit_text(&first)?;
        let second_host = super::super::explicit_text(&second)?;
        assert_ne!(first.identity, second.identity);
        assert_eq!(first_host.document_identity, first.identity);
        assert_eq!(second_host.document_identity, second.identity);
        assert!(std::rc::Rc::ptr_eq(&first_host.shared(), &original_shared));
        assert!(std::rc::Rc::ptr_eq(&second_host.shared(), &original_shared));
        assert_eq!(host.document_identity, original_identity);
        assert_record_state(first_host, second_host, &original_state);
        assert_eq!(fs::read(&path)?, original_bytes);
        Ok(())
    })
}

fn assert_record_state(
    first: &crate::FunctionalEditorHost,
    second: &crate::FunctionalEditorHost,
    original: &crate::DocumentState,
) {
    assert_eq!(first.state().text, original.text);
    assert_eq!(first.state().selection, original.selection);
    assert_eq!(second.state().text, original.text);
    assert_eq!(second.state().selection, original.selection);
}

#[test]
fn failed_materialization_keeps_unloaded_content_and_identity() -> TestResult {
    with_fs(|root| {
        let missing = root.join("missing.md");
        let mut registry = TextDocumentRegistry::new();
        let index = registry.append_unloaded(&missing);
        let identity = registry.records[index].identity;
        assert!(registry.activate_text(&missing, false).is_err());
        assert_eq!(registry.records[index].identity, identity);
        assert!(matches!(
            &registry.records[index].content,
            RecordContent::Unloaded
        ));
        assert_eq!(registry.active, None);
        Ok(())
    })
}

#[test]
fn close_and_reopen_creates_a_new_record_identity() -> TestResult {
    with_fs(|root| {
        let path = super::super::write(root, "reopen.md", b"document")?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&path, false)?;
        let original = registry.records[0].identity;
        assert_eq!(registry.force_close(0), Some(path.clone()));
        registry.activate_text(&path, false)?;
        assert_ne!(registry.records[0].identity, original);
        assert_eq!(
            active(&registry)?.document_identity,
            registry.records[0].identity
        );
        Ok(())
    })
}

#[test]
fn bootstrap_duplicate_raw_paths_receive_distinct_record_identities() -> TestResult {
    with_fs(|root| {
        let path = super::super::write(root, "duplicate.md", b"document")?;
        let mut registry = TextDocumentRegistry::new();
        registry.bootstrap_push(&path, false, false, false)?;
        registry.bootstrap_push(&path, false, false, false)?;
        assert_eq!(registry.records[0].raw_path, registry.records[1].raw_path);
        assert_ne!(registry.records[0].identity, registry.records[1].identity);
        Ok(())
    })
}
