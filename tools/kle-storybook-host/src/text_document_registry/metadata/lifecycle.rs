use super::support::{assert_queue, close_file};
use super::{
    Activation, LoadedDocuments, TestResult, TextDocumentRegistry, active, same_host, with_fs,
};
use crate::FunctionalEditorHost;
use std::fs;

#[test]
fn reopening_a_pinned_dirty_close_loads_disk_unpinned_without_consuming_history() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        let old = loaded.first_host.state();
        assert_eq!(loaded.registry.toggle_pin(0), Some(true));
        assert_eq!(loaded.registry.force_close(0), Some(loaded.first.clone()));
        assert_queue(&loaded.registry, root, &[("first.md", true)]);
        assert_eq!(loaded.first_host.state(), old);
        assert_eq!(
            loaded.registry.activate_text(&loaded.first, false)?,
            Activation::Opened
        );
        assert_eq!(loaded.registry.is_pinned(1), Some(false));
        assert_fresh_host(active(&loaded.registry)?, &loaded.first_host);
        assert_eq!(fs::read(&loaded.first)?, b"alpha");
        assert_queue(&loaded.registry, root, &[("first.md", true)]);
        assert_eq!(loaded.first_host.state(), old);
        Ok(())
    })
}

fn assert_fresh_host(actual: &FunctionalEditorHost, closed: &FunctionalEditorHost) {
    assert!(!same_host(actual, closed));
    let state = actual.state();
    assert_eq!(state.text, "alpha");
    assert!(!state.dirty);
    assert!(!state.read_only);
    assert_eq!((state.undo_len, state.redo_len), (0, 0));
}

#[test]
fn popping_a_deleted_path_consumes_metadata_without_loading_or_restoring_it() -> TestResult {
    with_fs(|root| {
        let mut registry = TextDocumentRegistry::new();
        let path = close_file(&mut registry, root, "deleted.md", true)?;
        fs::remove_file(&path)?;
        let (popped, pin) = registry.pop_recently_closed().ok_or("closed entry")?;
        assert_eq!(popped.as_os_str(), path.as_os_str());
        assert!(pin);
        assert_eq!(registry.open_count(), 0);
        assert_eq!(registry.active_path(), None);
        assert_eq!(registry.pop_recently_closed(), None);
        assert_queue(&registry, root, &[]);
        assert!(!path.try_exists()?);
        Ok(())
    })
}
