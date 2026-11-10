use super::{
    Activation, TestResult, TextDocumentRegistry, active, checkpoint::Checkpoint, edit,
    fixture::LoadedDocuments, history, same_host, with_fs,
};
use crate::HostError;
use katana_language_editor::editing::{ByteSelection, EditingError};
use std::fs;

#[test]
fn new_and_default_have_no_document_or_active_host() {
    for registry in [TextDocumentRegistry::new(), TextDocumentRegistry::default()] {
        assert_eq!(registry.open_count(), 0);
        assert_eq!(registry.active_path(), None);
        assert!(registry.active_host().is_none());
        assert_eq!(registry.paths().count(), 0);
    }
}

#[test]
fn opens_in_insertion_order_without_reordering_reused_hosts() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::new(root)?;
        assert_eq!(loaded.registry.open_count(), 2);
        assert_eq!(loaded.registry.active_path(), Some(loaded.second.as_path()));
        assert!(same_host(active(&loaded.registry)?, &loaded.second_host));
        assert_eq!(
            loaded.registry.activate_text(&loaded.first, true)?,
            Activation::Reused
        );
        assert_eq!(loaded.registry.active_path(), Some(loaded.first.as_path()));
        assert!(same_host(active(&loaded.registry)?, &loaded.first_host));
        assert_eq!(loaded.registry.open_count(), 2);
        assert_eq!(
            loaded.registry.paths().collect::<Vec<_>>(),
            vec![loaded.first.as_path(), loaded.second.as_path()]
        );
        assert_eq!(fs::read(&loaded.first)?, b"alpha");
        assert_eq!(fs::read(&loaded.second)?, b"beta");
        Ok(())
    })
}

#[test]
fn switching_preserves_nonempty_undo_redo_and_real_redo_effect() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        let expected = loaded.first_host.state();
        assert_eq!(expected.text, "edited");
        assert_eq!(expected.selection, ByteSelection::new(2, 5));
        assert!(expected.dirty);
        assert!(!expected.read_only);
        assert_eq!((expected.undo_len, expected.redo_len), (1, 1));
        let before = Checkpoint::capture(&loaded.registry)?;
        loaded.registry.activate_text(&loaded.second, false)?;
        assert_eq!(
            loaded.registry.activate_text(&loaded.first, true)?,
            Activation::Reused
        );
        before.assert_unchanged(&loaded.registry)?;
        assert_redo_effect(active(&loaded.registry)?, expected.revision)?;
        assert_eq!(fs::read(&loaded.first)?, b"alpha");
        assert_eq!(fs::read(&loaded.second)?, b"beta");
        Ok(())
    })
}

fn assert_redo_effect(host: &crate::FunctionalEditorHost, revision: u64) -> TestResult {
    history(host, true)?;
    let redone = host.state();
    assert_eq!(redone.text, "later");
    assert_eq!(redone.selection, ByteSelection::new(1, 4));
    assert_eq!(redone.revision, revision + 1);
    assert_eq!((redone.undo_len, redone.redo_len), (2, 0));
    assert!(redone.dirty);
    assert!(!redone.read_only);
    history(host, false)?;
    assert_eq!(host.state().text, "edited");
    assert_eq!(host.state().selection, ByteSelection::new(2, 5));
    assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
    Ok(())
}

#[test]
fn readonly_reuse_with_false_preserves_policy_and_rejects_edit_without_mutation() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        let readonly = loaded.second_host.state();
        assert!(readonly.read_only);
        loaded.registry.activate_text(&loaded.second, false)?;
        assert!(same_host(active(&loaded.registry)?, &loaded.second_host));
        assert_eq!(active(&loaded.registry)?.state(), readonly);
        let before = Checkpoint::capture(&loaded.registry)?;
        let result = edit(
            active(&loaded.registry)?,
            "blocked",
            ByteSelection::new(1, 4),
        );
        assert!(matches!(
            result,
            Err(HostError::Editing(EditingError::ReadOnly))
        ));
        before.assert_unchanged(&loaded.registry)
    })
}
