use super::super::{
    TestResult, TextDocumentRegistry, assert_io, fixture::LoadedDocuments, with_fs,
};
use super::support::{Retained, assert_queue};
use crate::{HostError, StorageError};
use std::{error::Error, fs, path::Path};

const INVALID_UTF8_FILE_CONTENT_BYTE: u8 = 0xff;

fn restore_error(registry: &mut TextDocumentRegistry) -> TestResult<crate::TextRestoreError> {
    let retained = Retained::capture(registry)?;
    let active = registry.active_path().map(Path::to_path_buf);
    let host = registry.active_host().cloned();
    let error = match registry.restore_last_text(false) {
        Err(error) => error,
        Ok(_) => return Err("invalid restore unexpectedly succeeded".into()),
    };
    Retained::assert_layout(&retained, registry)?;
    assert_eq!(
        registry.active_path().map(Path::as_os_str),
        active.as_deref().map(Path::as_os_str)
    );
    if let Some(host) = host {
        assert!(super::super::same_host(
            &host,
            super::super::active(registry)?
        ));
    } else {
        assert!(registry.active_host().is_none());
    }
    assert_queue(registry, &[]);
    assert!(std::ptr::eq(host_error_source(&error)?, &error.source));
    Ok(error)
}

fn host_error_source(error: &dyn Error) -> TestResult<&HostError> {
    error
        .source()
        .and_then(|source| source.downcast_ref::<HostError>())
        .ok_or_else(|| "missing original HostError".into())
}

#[test]
fn missing_path_error_keeps_raw_attempt_and_original_source() -> TestResult {
    with_fs(|root| {
        let path = root.join("missing.md");
        let expected = fs::canonicalize(&path).err().ok_or("missing path exists")?;
        let mut registry = LoadedDocuments::edited(root)?.registry;
        registry.push_recently_closed(path.clone(), false);
        let error = restore_error(&mut registry)?;
        assert_eq!(error.attempted_path, path);
        assert!(error.source().is_some());
        let HostError::Storage(StorageError::Io {
            path: actual,
            source,
        }) = host_error_source(&error)?
        else {
            return Err("expected storage I/O error".into());
        };
        assert_eq!(actual.as_os_str(), path.as_os_str());
        assert_io(source, &expected);
        assert!(!path.try_exists()?);
        Ok(())
    })
}

#[test]
fn directory_error_preserves_actual_io_kind_and_os_code() -> TestResult {
    with_fs(|root| {
        let directory = root.join("folder");
        fs::create_dir(&directory)?;
        let mut registry = LoadedDocuments::edited(root)?.registry;
        registry.push_recently_closed(directory.clone(), false);
        assert_read_failure(&mut registry, &directory)?;
        assert!(directory.is_dir());
        Ok(())
    })
}

pub(super) fn assert_read_failure(registry: &mut TextDocumentRegistry, raw: &Path) -> TestResult {
    let canonical = fs::canonicalize(raw)?;
    let expected = fs::read_to_string(&canonical)
        .err()
        .ok_or("invalid read succeeded")?;
    let error = restore_error(registry)?;
    assert_eq!(error.attempted_path.as_os_str(), raw.as_os_str());
    let HostError::Storage(StorageError::Io { path, source }) = host_error_source(&error)? else {
        return Err("expected storage I/O error".into());
    };
    assert_eq!(path.as_os_str(), canonical.as_os_str());
    assert_io(source, &expected);
    Ok(())
}

pub(super) fn verify_parent_alias_read_failure(file: &Path, alias: &Path) -> TestResult {
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(alias, false)?;
    registry.force_close(0);
    fs::write(file, [INVALID_UTF8_FILE_CONTENT_BYTE])?;
    assert_ne!(alias.as_os_str(), fs::canonicalize(alias)?.as_os_str());
    assert_read_failure(&mut registry, alias)?;
    assert_eq!(fs::read(file)?, [INVALID_UTF8_FILE_CONTENT_BYTE]);
    Ok(())
}
