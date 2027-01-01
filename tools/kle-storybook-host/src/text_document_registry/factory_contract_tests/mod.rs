use crate::text_document_registry::tests::{TestResult, with_fs};
use crate::text_document_registry::{Activation, TextDocumentRegistry};
use crate::{FunctionalEditorHost, clipboard::ClipboardError};
use std::{fs, path::Path};

mod capture;
mod fixture;
mod fs_capture;
mod host_capture;

use capture::Capture;
use fixture::{FIRST_SLOT, Fixture, INVALID_RAW_ACTIVE, INVALID_SLOT};
use fs_capture::Tree;

#[test]
fn disabled_lazy_hosts_remain_unconfigured() -> TestResult {
    with_fs(|root| {
        let path = root.join("disabled-lazy.md");
        fs::write(&path, "disk")?;
        let disk = Tree::capture(root)?;
        for read_only in [false, true] {
            for mut registry in [TextDocumentRegistry::new(), TextDocumentRegistry::default()] {
                registry.append_unloaded(&path);
                assert_eq!(
                    registry.activate_text(&path, read_only)?,
                    Activation::Reused
                );
                assert_disabled(registry.active_host().ok_or("lazy host")?)?;
                assert_eq!(
                    registry.active_host().ok_or("lazy host")?.state().read_only,
                    read_only
                );
                disk.unchanged()?;
            }
        }
        Ok(())
    })
}

#[test]
fn disabled_restore_hosts_remain_unconfigured() -> TestResult {
    with_fs(|root| {
        for lazy in [false, true] {
            for registry in [TextDocumentRegistry::new(), TextDocumentRegistry::default()] {
                default_restore(root, registry, lazy)?;
            }
        }
        Ok(())
    })
}

fn default_restore(root: &Path, mut registry: TextDocumentRegistry, lazy: bool) -> TestResult {
    let path = root.join("disabled-restore.md");
    fs::write(&path, "disk")?;
    let disk = Tree::capture(root)?;
    assert_eq!(registry.activate_text(&path, false)?, Activation::Opened);
    assert_eq!(registry.force_close(FIRST_SLOT), Some(path.clone()));
    let activation = if lazy {
        registry.append_unloaded(&path);
        Activation::Reused
    } else {
        Activation::Opened
    };
    assert_eq!(registry.restore_last_text(true)?, Some(activation));
    let host = registry.active_host().ok_or("restored host")?;
    assert!(host.state().read_only);
    assert_disabled(host)?;
    disk.unchanged()
}

fn assert_disabled(host: &FunctionalEditorHost) -> TestResult {
    let mut clipboard = host.shared().borrow().clipboard.clone();
    assert!(matches!(
        clipboard.prepare_write("disabled probe".to_owned()),
        Err(ClipboardError::Unconfigured)
    ));
    assert!(!clipboard.has_pending_write());
    assert!(clipboard.backend_is_uninitialized());
    Ok(())
}

#[test]
fn system_unloaded_failures_preserve_layout_hosts_and_all_fs_bytes() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root)?;
        for (slot, path) in fixture.failed_paths() {
            for active in [
                None,
                Some(FIRST_SLOT),
                Some(INVALID_SLOT),
                Some(INVALID_RAW_ACTIVE),
            ] {
                fixture.registry.active = active;
                let before = Capture::new(&fixture.registry, root)?;
                assert!(fixture.registry.activate_text(&path, true).is_err());
                before.unchanged(&fixture.registry)?;
                assert!(fixture.is_unloaded(slot));
            }
        }
        Ok(())
    })
}

#[test]
fn system_requested_failures_preserve_layout_hosts_and_all_fs_bytes() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root)?;
        for (slot, path) in fixture.failed_paths() {
            for active in [
                None,
                Some(FIRST_SLOT),
                Some(INVALID_SLOT),
                Some(INVALID_RAW_ACTIVE),
            ] {
                fixture.registry.active = active;
                let before = Capture::new(&fixture.registry, root)?;
                assert!(
                    fixture
                        .registry
                        .materialize_requested_text(slot, &path, true)
                        .is_err()
                );
                before.unchanged(&fixture.registry)?;
                assert!(fixture.is_unloaded(slot));
            }
        }
        Ok(())
    })
}

#[test]
fn loaded_requested_noop_preserves_exact_pending_both_rcs_history_notice_and_fs() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root)?;
        for (slot, path, read_only) in fixture.loaded_targets() {
            fixture.registry.active = Some(slot);
            let before = Capture::new(&fixture.registry, root)?;
            fixture
                .registry
                .materialize_requested_text(slot, &path, read_only)?;
            before.unchanged(&fixture.registry)?;
        }
        Ok(())
    })
}

#[test]
fn loaded_reselection_preserves_exact_pending_both_rcs_history_notice_and_fs() -> TestResult {
    with_fs(|root| {
        let mut fixture = Fixture::new(root)?;
        for (slot, path, read_only) in fixture.loaded_targets() {
            fixture.registry.active = Some(slot);
            let before = Capture::new(&fixture.registry, root)?;
            assert_eq!(
                fixture.registry.activate_text(&path, read_only)?,
                Activation::Reused
            );
            before.unchanged(&fixture.registry)?;
        }
        Ok(())
    })
}
