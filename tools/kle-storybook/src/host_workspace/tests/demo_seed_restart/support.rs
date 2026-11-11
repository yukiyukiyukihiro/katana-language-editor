use super::{Fixture, TestResult, WorkspaceStartupError, demo_documents};
use serde_json::json;
use std::path::Path;

pub(super) fn assert_seed_blocker_error(error: WorkspaceStartupError, root: &Path) -> TestResult {
    use kle_storybook_host::{HostError, StorageError};
    match error {
        WorkspaceStartupError::Io { path, source } => {
            assert_eq!(path, root.join("document.md"));
            assert_ne!(source.kind(), std::io::ErrorKind::NotFound);
            eprintln!(
                "seed probe: kind={:?}, raw_os_error={:?}",
                source.kind(),
                source.raw_os_error()
            );
        }
        WorkspaceStartupError::Host(HostError::Storage(StorageError::Io { path, source })) => {
            assert_eq!(path, root);
            eprintln!(
                "seed host storage: kind={:?}, raw_os_error={:?}",
                source.kind(),
                source.raw_os_error()
            );
        }
        other => return Err(format!("unexpected root blocker error: {other:?}").into()),
    }
    Ok(())
}

pub(super) fn assert_seed_recovered(fixture: &Fixture, root: &Path) -> TestResult {
    let documents = demo_documents::read_or_create(root, &fixture.config)?;
    let document = root.join("document.md");
    assert_eq!(
        std::fs::read_to_string(&document)?,
        kle_storybook_host::INITIAL_DOCUMENT
    );
    assert_eq!(
        documents.settings()["workspace"]["open_tabs"],
        json!([document])
    );
    assert_eq!(fixture.read("settings.json")?, documents.settings());
    assert_eq!(fixture.read("global.json")?, documents.global());
    Ok(())
}

pub(super) fn assert_recovered_noclobber(fixture: &Fixture, root: &Path) -> TestResult {
    let document = root.join("document.md");
    std::fs::write(&document, b"caller body after recovery")?;
    let settings_path = fixture.config.join("settings.json");
    let global_path = fixture.config.join("global.json");
    let settings_bytes = std::fs::read(&settings_path)?;
    let global_bytes = std::fs::read(&global_path)?;
    let documents = demo_documents::read_or_create(root, &fixture.config)?;
    assert_eq!(std::fs::read(document)?, b"caller body after recovery");
    assert_eq!(std::fs::read(settings_path)?, settings_bytes);
    assert_eq!(std::fs::read(global_path)?, global_bytes);
    assert_eq!(fixture.read("settings.json")?, documents.settings());
    assert_eq!(fixture.read("global.json")?, documents.global());
    Ok(())
}
