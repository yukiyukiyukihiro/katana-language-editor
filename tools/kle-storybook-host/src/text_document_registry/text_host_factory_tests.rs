use super::{Activation, RecordContent, TextDocumentRegistry};
use crate::{FunctionalEditorHost, clipboard::ClipboardError};
use std::{fs, path::PathBuf, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

const FIRST_SLOT: usize = 0;

type ReuseFixture = (tempfile::TempDir, PathBuf, PathBuf, TextDocumentRegistry);

fn reuse_fixture() -> TestResult<ReuseFixture> {
    let directory = tempfile::tempdir()?;
    let missing_path = directory.path().join("missing.md");
    let loaded_path = directory.path().join("loaded.md");
    fs::write(&loaded_path, "loaded")?;
    let registry = TextDocumentRegistry::new_with_system_clipboard();
    Ok((directory, missing_path, loaded_path, registry))
}

fn clipboard_state(host: &FunctionalEditorHost) -> crate::clipboard::ClipboardState {
    host.shared().borrow().clipboard.clone()
}

#[path = "factory_contract_tests/mod.rs"]
mod contracts;

fn assert_system_clipboard(host: &FunctionalEditorHost) -> TestResult {
    let mut clipboard = clipboard_state(host);
    assert!(clipboard.prepare_write("candidate".to_owned()).is_ok());
    assert!(matches!(clipboard.read_text(), Ok(text) if text == "candidate"));
    assert!(clipboard.backend_is_uninitialized());
    assert!(!host.shared().borrow().clipboard.has_pending_write());
    Ok(())
}

#[test]
fn defaults_keep_new_hosts_unconfigured() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("new.md");
    fs::write(&path, "text")?;
    let mut registry = TextDocumentRegistry::new();

    assert_eq!(registry.activate_text(&path, false)?, Activation::Opened);
    let mut clipboard = clipboard_state(registry.active_host().ok_or("active host")?);
    assert!(matches!(
        clipboard.prepare_write("candidate".to_owned()),
        Err(ClipboardError::Unconfigured)
    ));
    Ok(())
}

#[test]
fn system_factory_configures_new_and_lazy_restored_hosts() -> TestResult {
    let directory = tempfile::tempdir()?;
    let new_path = directory.path().join("new.md");
    let lazy_path = directory.path().join("lazy.md");
    fs::write(&new_path, "new")?;
    fs::write(&lazy_path, "lazy")?;
    let mut registry = TextDocumentRegistry::new_with_system_clipboard();

    assert_eq!(
        registry.activate_text(&new_path, false)?,
        Activation::Opened
    );
    assert_system_clipboard(registry.active_host().ok_or("new active host")?)?;

    registry.append_unloaded(&lazy_path);
    assert_eq!(
        registry.activate_text(&lazy_path, true)?,
        Activation::Reused
    );
    let lazy = registry.active_host().ok_or("lazy active host")?;
    assert!(lazy.state().read_only);
    assert_system_clipboard(lazy)?;
    Ok(())
}

#[test]
fn restored_host_uses_system_factory() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("restored.md");
    fs::write(&path, "restored")?;
    let mut registry = TextDocumentRegistry::new_with_system_clipboard();

    assert_eq!(registry.activate_text(&path, false)?, Activation::Opened);
    registry.force_close(registry.open_count() - 1);
    assert_eq!(registry.restore_last_text(true)?, Some(Activation::Opened));
    assert_system_clipboard(registry.active_host().ok_or("restored active host")?)?;
    Ok(())
}

#[test]
fn requested_spelling_materialization_uses_system_factory() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("requested.md");
    fs::write(&path, "text")?;
    let mut registry = TextDocumentRegistry::new_with_system_clipboard();
    registry.append_unloaded(&path);
    registry.select_registered_slot(FIRST_SLOT)?;

    registry.materialize_requested_text(FIRST_SLOT, &path, false)?;
    assert_system_clipboard(registry.active_host().ok_or("requested host")?)?;
    Ok(())
}

#[test]
fn failed_load_preserves_registry_and_reused_host_state() -> TestResult {
    let (_directory, missing_path, loaded_path, mut registry) = reuse_fixture()?;
    assert_eq!(
        registry.activate_text(&loaded_path, true)?,
        Activation::Opened
    );
    let original = registry.active_host().ok_or("original host")?.clone();
    let shared = original.shared();
    let mut clipboard = shared.borrow().clipboard.clone();
    clipboard.prepare_write("pending".to_owned())?;
    shared.borrow_mut().clipboard = clipboard;
    let before = shared.borrow().clipboard.clone();
    assert!(registry.activate_text(&missing_path, false).is_err());
    assert_eq!(registry.open_count(), 1);
    assert_eq!(registry.active_path(), Some(loaded_path.as_path()));
    assert!(matches!(
        &registry.records[FIRST_SLOT].content,
        RecordContent::Text(_)
    ));
    assert_eq!(
        registry.activate_text(&loaded_path, false)?,
        Activation::Reused
    );
    let reused = registry.active_host().ok_or("reused host")?;
    assert!(Rc::ptr_eq(&shared, &reused.shared()));
    assert!(shared.borrow().snapshot.is_read_only());
    assert!(shared.borrow().clipboard.has_pending_write());
    assert!(shared.borrow().clipboard.shares_backend_with(&before));
    Ok(())
}
