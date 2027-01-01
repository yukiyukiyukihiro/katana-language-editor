use super::super::{
    Activation, TestResult, TextDocumentRegistry, active, same_host, with_fs, write,
};
use super::support::{Retained, assert_fresh, assert_queue};
use crate::text_document_registry::tests::explicit_text;
use crate::{HostError, StorageError, TextRestoreError};
use std::{
    cell::RefCell,
    error::Error,
    ffi::OsString,
    fs,
    os::unix::{ffi::OsStringExt, fs::symlink},
    path::{Path, PathBuf},
    rc::Rc,
};

type EffectSnapshot = (
    super::super::super::FunctionalEditorHost,
    Rc<RefCell<Option<String>>>,
    Option<String>,
);

const MACOS_INVALID_FILENAME_OS_ERROR: i32 = 92;
const NON_UTF8_FILE_BYTE: u8 = 0xff;
const NON_UTF8_FILENAME_BYTES: &[u8] = b"raw-\xff.md";

fn capture_effects(registry: &TextDocumentRegistry) -> TestResult<Vec<EffectSnapshot>> {
    registry
        .records
        .iter()
        .map(|record| {
            let host = explicit_text(record)?.clone();
            let slot = host.effect_error_slot();
            *slot.borrow_mut() = Some(format!("retained-effect-{}", record.raw_path.display()));
            Ok((host.clone(), slot, host.last_effect_error()))
        })
        .collect()
}

fn assert_effects(registry: &TextDocumentRegistry, snapshots: &[EffectSnapshot]) -> TestResult {
    assert_eq!(snapshots.len(), registry.records.len());
    for (record, (host, slot, value)) in registry.records.iter().zip(snapshots) {
        let actual_slot = explicit_text(record)?.effect_error_slot();
        assert!(Rc::ptr_eq(slot, &actual_slot));
        assert_eq!(actual_slot.borrow().clone(), *value);
        assert_eq!(host.last_effect_error(), *value);
    }
    Ok(())
}

fn verify_non_utf8_restore() -> TestResult {
    with_fs(|root| {
        let path = root.join(OsString::from_vec(NON_UTF8_FILENAME_BYTES.to_vec()));
        match fs::write(&path, b"disk") {
            Ok(()) => verify_created_non_utf8_restore(path),
            Err(error)
                if cfg!(target_os = "macos")
                    && error.raw_os_error() == Some(MACOS_INVALID_FILENAME_OS_ERROR) =>
            {
                verify_rejected_non_utf8_restore(root, &path, &error)
            }
            Err(error) => Err(error.into()),
        }
    })
}

fn verify_created_non_utf8_restore(path: PathBuf) -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&path, false)?;
    let old = active(&registry)?.clone();
    registry.toggle_pin(0);
    registry.force_close(0);
    assert_queue(&registry, &[(path.clone(), true)]);
    assert_eq!(registry.restore_last_text(true)?, Some(Activation::Opened));
    assert!(!same_host(&old, active(&registry)?));
    assert_fresh(active(&registry)?, "disk", true);
    assert_eq!(
        registry.active_path().map(std::path::Path::as_os_str),
        Some(path.as_os_str())
    );
    assert_eq!(registry.is_pinned(0), Some(true));
    assert_queue(&registry, &[]);
    assert_eq!(fs::read(&path)?, b"disk");
    Ok(())
}

fn verify_rejected_non_utf8_restore(
    root: &Path,
    path: &Path,
    creation: &std::io::Error,
) -> TestResult {
    if !cfg!(target_os = "macos") {
        return Err("unexpected non-UTF8 filename rejection outside macOS".into());
    }
    assert_eq!(
        creation.raw_os_error(),
        Some(MACOS_INVALID_FILENAME_OS_ERROR)
    );
    let expected = fs::canonicalize(path).err().ok_or("raw path resolved")?;
    assert_eq!(expected.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(expected.raw_os_error(), Some(2));
    assert_eq!(fs::read_dir(root)?.collect::<Result<Vec<_>, _>>()?.len(), 0);
    let mut registry = super::super::fixture::LoadedDocuments::edited(root)?.registry;
    registry.push_recently_closed(path.to_path_buf(), true);
    assert_queue(&registry, &[(path.to_path_buf(), true)]);
    assert_rejected_restore(&mut registry, path, &expected)?;
    assert_eq!(fs::read_dir(root)?.collect::<Result<Vec<_>, _>>()?.len(), 2);
    Ok(())
}

fn assert_rejected_restore(
    registry: &mut TextDocumentRegistry,
    path: &Path,
    expected: &std::io::Error,
) -> TestResult {
    let retained = Retained::capture(registry)?;
    let effects = capture_effects(registry)?;
    let host = active(registry)?.clone();
    let active_path = registry.active_path().map(Path::to_path_buf);
    let error = registry
        .restore_last_text(true)
        .err()
        .ok_or("raw restore succeeded")?;
    Retained::assert_layout(&retained, registry)?;
    assert_effects(registry, &effects)?;
    assert!(same_host(&host, active(registry)?));
    assert_eq!(
        registry.active_path().map(Path::as_os_str),
        active_path.as_deref().map(Path::as_os_str)
    );
    assert_queue(registry, &[]);
    assert_typed_raw_error(&error, path, expected)
}

fn assert_typed_raw_error(
    error: &TextRestoreError,
    raw: &Path,
    expected: &std::io::Error,
) -> TestResult {
    assert_eq!(error.attempted_path.as_os_str(), raw.as_os_str());
    let source = error
        .source()
        .and_then(|source| source.downcast_ref::<HostError>())
        .ok_or("missing original HostError")?;
    assert!(std::ptr::eq(source, &error.source));
    let HostError::Storage(StorageError::Io { path, source }) = source else {
        return Err("expected storage I/O error".into());
    };
    assert_eq!(path.as_os_str(), raw.as_os_str());
    super::super::assert_io(source, expected);
    Ok(())
}

fn verify_symlink_failure_keeps_raw_attempt_and_canonical_io_details() -> TestResult {
    with_fs(|root| {
        let target = write(root, "target.md", b"valid")?;
        let link = root.join("alias.md");
        symlink(&target, &link)?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&link, false)?;
        registry.force_close(0);
        fs::write(&target, [NON_UTF8_FILE_BYTE])?;
        assert_ne!(link.as_os_str(), fs::canonicalize(&link)?.as_os_str());
        super::typed_errors::assert_read_failure(&mut registry, &link)?;
        assert_eq!(fs::read(&target)?, [NON_UTF8_FILE_BYTE]);
        Ok(())
    })
}

pub(super) fn verify_unix_regressions() -> TestResult {
    verify_non_utf8_restore()?;
    verify_symlink_failure_keeps_raw_attempt_and_canonical_io_details()
}
