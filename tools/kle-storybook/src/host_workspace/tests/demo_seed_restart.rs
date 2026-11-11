mod support;

use super::super::{WorkspaceStartupError, demo_documents};
use super::{Fixture, TestResult, global, settings};
use serde_json::json;
use support::{assert_recovered_noclobber, assert_seed_blocker_error, assert_seed_recovered};

#[test]
fn invalid_global_rejects_without_seed_and_restart_recovers() -> TestResult {
    let fixture = Fixture::new()?;
    let document = fixture.directory.path().join("document.md");
    let global_path = fixture.config.join("global.json");
    std::fs::write(&global_path, b"{broken caller global")?;
    assert!(matches!(
        demo_documents::read_or_create(fixture.directory.path(), &fixture.config),
        Err(WorkspaceStartupError::Json { .. })
    ));
    assert!(!fixture.config.join("settings.json").exists());
    assert!(!document.exists());
    assert_eq!(std::fs::read(&global_path)?, b"{broken caller global");
    fixture.write("global.json", &global())?;
    let global_bytes = std::fs::read(&global_path)?;
    let documents = demo_documents::read_or_create(fixture.directory.path(), &fixture.config)?;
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
    assert_eq!(std::fs::read(global_path)?, global_bytes);
    Ok(())
}

#[test]
fn existing_caller_settings_do_not_recreate_missing_documents() -> TestResult {
    let fixture = Fixture::new()?;
    let root = fixture.directory.path();
    let sample = root.join("document.md");
    let caller = root.join("caller-missing.md");
    let value = settings(root, &[sample.clone(), caller.clone()]);
    fixture.write("settings.json", &value)?;
    fixture.write("global.json", &global())?;
    let settings_bytes = std::fs::read(fixture.config.join("settings.json"))?;
    let global_bytes = std::fs::read(fixture.config.join("global.json"))?;
    let documents = demo_documents::read_or_create(root, &fixture.config)?;
    assert!(!sample.exists());
    assert!(!caller.exists());
    assert_eq!(documents.settings(), value);
    assert_eq!(
        std::fs::read(fixture.config.join("settings.json"))?,
        settings_bytes
    );
    assert_eq!(
        std::fs::read(fixture.config.join("global.json"))?,
        global_bytes
    );
    Ok(())
}

#[test]
fn seed_io_failure_does_not_publish_settings_or_global() -> TestResult {
    let fixture = Fixture::new()?;
    let root = fixture.directory.path().join("blocked-root");
    std::fs::write(&root, b"caller root blocker")?;
    let error = match demo_documents::read_or_create(&root, &fixture.config) {
        Err(error) => error,
        Ok(_) => return Err("root blocker must reject seed".into()),
    };
    assert_seed_blocker_error(error, &root)?;
    assert!(!fixture.config.join("settings.json").exists());
    assert!(!fixture.config.join("global.json").exists());
    assert_eq!(std::fs::read(&root)?, b"caller root blocker");
    let blocker = fixture.directory.path().join("preserved-root-blocker");
    std::fs::rename(&root, &blocker)?;
    std::fs::create_dir(&root)?;
    assert_eq!(std::fs::read(&blocker)?, b"caller root blocker");
    assert_seed_recovered(&fixture, &root)?;
    assert_recovered_noclobber(&fixture, &root)?;
    Ok(())
}

#[test]
fn wrong_typed_global_is_admitted_before_settings_publish_or_seed() -> TestResult {
    let fixture = Fixture::new()?;
    let mut value = global();
    value["persisted"] = json!(42);
    fixture.write("global.json", &value)?;
    let before = std::fs::read(fixture.config.join("global.json"))?;
    assert!(matches!(
        demo_documents::read_or_create(fixture.directory.path(), &fixture.config),
        Err(WorkspaceStartupError::Admission(_))
    ));
    assert!(!fixture.config.join("settings.json").exists());
    assert!(!fixture.directory.path().join("document.md").exists());
    assert_eq!(std::fs::read(fixture.config.join("global.json"))?, before);
    Ok(())
}

#[test]
fn wrong_typed_settings_are_admitted_before_global_publish() -> TestResult {
    let fixture = Fixture::new()?;
    let value = json!({ "workspace": { "open_tabs": 42, "active_tab_idx": null } });
    fixture.write("settings.json", &value)?;
    let before = std::fs::read(fixture.config.join("settings.json"))?;
    assert!(matches!(
        demo_documents::read_or_create(fixture.directory.path(), &fixture.config),
        Err(WorkspaceStartupError::Admission(_))
    ));
    assert!(!fixture.config.join("global.json").exists());
    assert!(!fixture.directory.path().join("document.md").exists());
    assert_eq!(std::fs::read(fixture.config.join("settings.json"))?, before);
    Ok(())
}

#[cfg(unix)]
#[test]
fn global_symlink_is_refused_before_settings_publish_or_seed() -> TestResult {
    let fixture = Fixture::new()?;
    let outside = fixture.directory.path().join("caller-global.json");
    let bytes = serde_json::to_vec(&global())?;
    std::fs::write(&outside, &bytes)?;
    std::os::unix::fs::symlink(&outside, fixture.config.join("global.json"))?;
    assert!(matches!(
        demo_documents::read_or_create(fixture.directory.path(), &fixture.config),
        Err(WorkspaceStartupError::Io { source, .. })
            if source.kind() == std::io::ErrorKind::InvalidInput
    ));
    assert!(!fixture.config.join("settings.json").exists());
    assert!(!fixture.directory.path().join("document.md").exists());
    assert_eq!(std::fs::read(outside)?, bytes);
    Ok(())
}
