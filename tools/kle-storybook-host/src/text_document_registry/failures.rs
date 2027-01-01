use super::{
    TestResult, TextDocumentRegistry, assert_io, checkpoint::Checkpoint, fixture::LoadedDocuments,
    with_fs, write,
};
use crate::{HostError, StorageError};
use std::{fs, io, path::Path};

#[test]
fn missing_canonicalize_error_preserves_all_loaded_documents() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        let missing = root.join("missing.md");
        let expected = fs::canonicalize(&missing)
            .err()
            .ok_or("missing path resolved")?;
        let before = Checkpoint::capture(&loaded.registry)?;
        LoadFailure::assert_load(&mut loaded.registry, &missing, &missing, &expected, false)?;
        before.assert_unchanged(&loaded.registry)?;
        assert_eq!(
            loaded.registry.activate_filename(&missing, false)?,
            super::Activation::Missing
        );
        before.assert_unchanged(&loaded.registry)?;
        assert!(!missing.exists());
        Ok(())
    })
}

#[test]
fn invalid_utf8_read_error_keeps_original_canonical_path_and_source() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        let invalid = write(root, "invalid.md", &[0xff, 0xfe])?;
        fs::create_dir(root.join("child"))?;
        let raw = root.join("child").join("..").join("invalid.md");
        assert_ne!(raw, fs::canonicalize(&raw)?);
        LoadFailure::assert_read(&mut loaded.registry, &raw)?;
        assert_eq!(fs::read(&invalid)?, [0xff, 0xfe]);
        Ok(())
    })
}

#[test]
fn directory_read_error_is_observed_from_this_os_not_assumed() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        let directory = root.join("folder");
        fs::create_dir(&directory)?;
        LoadFailure::assert_read(&mut loaded.registry, &directory)?;
        assert!(fs::metadata(&directory)?.is_dir());
        assert_eq!(fs::read_dir(&directory)?.count(), 0);
        Ok(())
    })
}

#[test]
fn failed_first_load_retains_no_document_and_no_active_host() -> TestResult {
    with_fs(|root| {
        let mut registry = TextDocumentRegistry::default();
        let missing = root.join("missing.md");
        let expected = fs::canonicalize(&missing)
            .err()
            .ok_or("missing path resolved")?;
        let before = Checkpoint::capture(&registry)?;
        LoadFailure::assert_load(&mut registry, &missing, &missing, &expected, false)?;
        before.assert_unchanged(&registry)
    })
}

pub(super) struct LoadFailure;

impl LoadFailure {
    pub(super) fn assert_read(registry: &mut TextDocumentRegistry, path: &Path) -> TestResult {
        let canonical = fs::canonicalize(path)?;
        let expected = fs::read_to_string(&canonical)
            .err()
            .ok_or("unexpected readable text")?;
        let before = Checkpoint::capture(registry)?;
        for filename in [false, true] {
            Self::assert_load(registry, path, &canonical, &expected, filename)?;
            before.assert_unchanged(registry)?;
        }
        Ok(())
    }

    fn assert_load(
        registry: &mut TextDocumentRegistry,
        input: &Path,
        expected_path: &Path,
        expected: &io::Error,
        filename: bool,
    ) -> TestResult {
        let result = if filename {
            registry.activate_filename(input, true)
        } else {
            registry.activate_text(input, true)
        };
        let Err(HostError::Storage(StorageError::Io { path, source })) = result else {
            return Err(format!("expected storage I/O error, got {result:?}").into());
        };
        assert_eq!(path, expected_path);
        assert_io(&source, expected);
        Ok(())
    }
}
