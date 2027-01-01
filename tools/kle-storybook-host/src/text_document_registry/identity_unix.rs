use super::{
    Activation, TestResult, TextDocumentRegistry, active, checkpoint::Checkpoint, same_host,
    with_fs, write,
};
use std::{fs, os::unix::fs::symlink};

#[test]
fn filename_gate_and_raw_symlink_identity_are_distinct_from_storage_path() -> TestResult {
    with_fs(|root| {
        let file = write(root, "alias.md", b"unchanged")?;
        let alias = root.join("link.md");
        symlink(&file, &alias)?;
        let mut registry = TextDocumentRegistry::new();
        assert_eq!(
            registry.activate_filename(&file, false)?,
            Activation::Opened
        );
        let first = active(&registry)?.clone();
        assert_eq!(registry.activate_text(&alias, false)?, Activation::Opened);
        assert_eq!(registry.active_path(), Some(alias.as_path()));
        assert_eq!(fs::canonicalize(&alias)?, fs::canonicalize(&file)?);
        assert_eq!(registry.open_count(), 2);
        assert!(!same_host(&first, active(&registry)?));
        let before = Checkpoint::capture(&registry)?;
        assert_eq!(
            registry.activate_filename(&alias, true)?,
            Activation::Reused
        );
        before.assert_unchanged(&registry)
    })
}

#[test]
fn failed_symlink_read_reports_canonical_target_not_raw_registry_key() -> TestResult {
    with_fs(|root| {
        let invalid = write(root, "invalid.md", &[0xff, 0xfe])?;
        let alias = root.join("invalid-link.md");
        symlink(&invalid, &alias)?;
        let mut loaded = super::fixture::LoadedDocuments::edited(root)?;
        assert_ne!(alias, fs::canonicalize(&alias)?);
        super::failures::LoadFailure::assert_read(&mut loaded.registry, &alias)?;
        assert_eq!(fs::read(&invalid)?, [0xff, 0xfe]);
        Ok(())
    })
}
