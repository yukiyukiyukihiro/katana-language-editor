use super::{Activation, TestResult, TextDocumentRegistry, with_fs, write};
use crate::host::FunctionalEditorHost;
use std::{cell::RefCell, fs, path::Path, rc::Rc};

type EffectSnapshot = (Rc<RefCell<Option<String>>>, Option<String>);

fn capture_effect(host: &FunctionalEditorHost) -> EffectSnapshot {
    let slot = host.effect_error_slot();
    *slot.borrow_mut() = Some("metadata-effect".into());
    (slot, host.last_effect_error())
}

fn assert_effect(host: &FunctionalEditorHost, snapshot: &EffectSnapshot) {
    assert!(Rc::ptr_eq(&snapshot.0, &host.effect_error_slot()));
    assert_eq!(snapshot.0.borrow().clone(), snapshot.1);
    assert_eq!(host.last_effect_error(), snapshot.1);
}

fn assert_active_path(registry: &TextDocumentRegistry, path: &Path) {
    assert_eq!(
        registry.active_path().map(Path::as_os_str),
        Some(path.as_os_str())
    );
}

fn assert_raw_close_and_pop(path: &Path) -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    assert_eq!(registry.activate_text(path, false)?, Activation::Opened);
    assert_loaded_raw_close_and_pop(registry, path, path)
}

fn assert_loaded_raw_close_and_pop(
    mut registry: TextDocumentRegistry,
    path: &Path,
    disk: &Path,
) -> TestResult {
    let host = super::active(&registry)?.clone();
    let state = host.state();
    let effect = capture_effect(&host);
    assert_eq!(registry.toggle_pin(0), Some(true));
    assert!(super::same_host(&host, super::active(&registry)?));
    assert_effect(super::active(&registry)?, &effect);
    assert_active_path(&registry, path);
    assert_effect(super::active(&registry)?, &effect);
    let closed = registry.force_close(0).ok_or("closed raw path")?;
    assert_eq!(closed.as_os_str(), path.as_os_str());
    let entries = registry.recently_closed().collect::<Vec<_>>();
    assert_eq!(entries, vec![(path, true)]);
    assert_eq!(entries[0].0.as_os_str(), path.as_os_str());
    let (popped, pin) = registry.pop_recently_closed().ok_or("raw history entry")?;
    assert_eq!(popped.as_os_str(), path.as_os_str());
    assert!(pin);
    assert_eq!(registry.pop_recently_closed(), None);
    assert_eq!(host.state(), state);
    assert_eq!(fs::read(disk)?, b"disk");
    Ok(())
}

#[test]
fn dot_spelling_and_parent_alias_are_not_replaced_by_canonical_storage_paths() -> TestResult {
    with_fs(|root| {
        let file = write(root, "raw.md", b"disk")?;
        let dotted = root.join(".").join("raw.md");
        assert_eq!(dotted, file);
        assert_ne!(dotted.as_os_str(), file.as_os_str());
        assert_raw_close_and_pop(&dotted)?;
        fs::create_dir(root.join("child"))?;
        let alias = root.join("child").join("..").join("raw.md");
        assert_ne!(alias, file);
        assert_eq!(fs::canonicalize(&alias)?, fs::canonicalize(&file)?);
        assert_raw_close_and_pop(&alias)
    })
}

#[cfg(unix)]
#[test]
fn non_utf8_raw_path_survives_pin_queue_and_pop_without_lossy_conversion() -> TestResult {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    with_fs(|root| {
        let path = root.join(OsString::from_vec(b"raw-\xff.md".to_vec()));
        let disk = write(root, "raw-valid.md", b"disk")?;
        let mut registry = TextDocumentRegistry::new();
        assert_eq!(registry.activate_text(&disk, false)?, Activation::Opened);
        let host = super::active(&registry)?;
        let selection = katana_language_editor::editing::ByteSelection::new(0, 0);
        super::edit(host, "first", selection)?;
        super::edit(host, "second", selection)?;
        super::history(host, false)?;
        assert!(host.state().undo_len > 0 && host.state().redo_len > 0);
        registry.records[0].raw_path = path.clone();
        assert_loaded_raw_close_and_pop(registry, &path, &disk)
    })
}
