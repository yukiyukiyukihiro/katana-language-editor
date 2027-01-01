use super::super::fixture::LoadedDocuments;
use super::super::{Activation, TestResult, TextDocumentRegistry, active, with_fs, write};
use super::support::{Retained, assert_queue};
use crate::{HostError, StorageError};
use std::{error::Error, fs, io, path::PathBuf};

struct FailedRestore {
    registry: TextDocumentRegistry,
    good: PathBuf,
    bad: PathBuf,
}

fn seed_failed_restore(root: &std::path::Path, keep_old_active: bool) -> TestResult<FailedRestore> {
    let good = write(root, "good.md", b"good")?;
    let bad = write(root, "bad.md", b"bad")?;
    let mut registry = if keep_old_active {
        let mut loaded = LoadedDocuments::edited(root)?;
        loaded.registry.toggle_pin(1);
        loaded.registry
    } else {
        TextDocumentRegistry::new()
    };
    registry.activate_text(&good, false)?;
    registry.force_close(registry.open_count() - 1);
    registry.activate_text(&bad, false)?;
    registry.toggle_pin(registry.open_count() - 1);
    let index = registry
        .paths()
        .position(|path| path == bad)
        .ok_or("bad record")?;
    registry.force_close(index);
    fs::remove_file(&bad)?;
    assert_queue(&registry, &[(good.clone(), false), (bad.clone(), true)]);
    Ok(FailedRestore {
        registry,
        good,
        bad,
    })
}

fn assert_error_payload(
    registry: &mut TextDocumentRegistry,
    bad: &std::path::Path,
    good: &std::path::Path,
    active_before: Option<&std::path::Path>,
) -> TestResult {
    let retained = Retained::capture(registry)?;
    let old_host = registry.active_host().cloned();
    let error = match registry.restore_last_text(false) {
        Err(error) => error,
        Ok(_) => return Err("missing path unexpectedly restored".into()),
    };
    assert_eq!(error.attempted_path, bad);
    assert_queue(registry, &[(good.to_path_buf(), false)]);
    assert_eq!(registry.active_path(), active_before);
    Retained::assert_layout(&retained, registry)?;
    if let Some(host) = old_host {
        assert!(super::super::same_host(&host, active(registry)?));
    } else {
        assert!(registry.active_host().is_none());
    }
    assert_eq!(fs::read(good)?, b"good");
    assert!(!bad.try_exists()?);
    assert_storage_not_found(&error, bad)
}

fn assert_storage_not_found(error: &dyn Error, bad: &std::path::Path) -> TestResult {
    let source = error
        .source()
        .and_then(|source| source.downcast_ref::<HostError>())
        .ok_or("missing HostError source")?;
    let HostError::Storage(StorageError::Io { path, source }) = source else {
        return Err("expected typed storage I/O error".into());
    };
    assert_eq!(path, bad);
    assert_eq!(source.kind(), io::ErrorKind::NotFound);
    Ok(())
}

fn assert_next_restore_consumes_good_then_empty(
    registry: &mut TextDocumentRegistry,
    good: &std::path::Path,
) -> TestResult {
    let retained = Retained::capture(registry)?;
    assert_eq!(registry.restore_last_text(false)?, Some(Activation::Opened));
    assert_eq!(active(registry)?.state().text, "good");
    super::support::assert_fresh(active(registry)?, "good", false);
    assert_eq!(registry.active_path(), Some(good));
    assert_queue(registry, &[]);
    for item in retained {
        item.assert_content(registry)?;
    }
    let empty = super::super::checkpoint::Checkpoint::capture(registry)?;
    assert_eq!(registry.restore_last_text(false)?, None);
    empty.assert_unchanged(registry)
}

fn exercise_failed_then_successful_restore(keep_old_active: bool) -> TestResult {
    with_fs(|root| {
        let FailedRestore {
            mut registry,
            good,
            bad,
        } = seed_failed_restore(root, keep_old_active)?;
        let old_active = registry.active_path().map(PathBuf::from);
        assert_error_payload(&mut registry, &bad, &good, old_active.as_deref())?;
        assert_next_restore_consumes_good_then_empty(&mut registry, &good)
    })
}

#[test]
fn failed_restore_consumes_one_entry_with_old_active_some_and_none() -> TestResult {
    exercise_failed_then_successful_restore(true)?;
    exercise_failed_then_successful_restore(false)
}
