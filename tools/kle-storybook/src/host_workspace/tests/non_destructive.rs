use super::super::{WorkspaceStartupError, demo_documents};
use super::{Fixture, TestResult, global, settings};
use serde_json::json;

#[test]
fn existing_demo_body_settings_and_global_keep_caller_unknown_fields() -> TestResult {
    let fixture = Fixture::new()?;
    let document = fixture.directory.path().join("document.md");
    std::fs::write(&document, "caller body, not a sample")?;
    fixture.write(
        "settings.json",
        &settings(fixture.directory.path(), std::slice::from_ref(&document)),
    )?;
    fixture.write("global.json", &global())?;
    let host = fixture.start(Vec::new())?;
    assert_eq!(
        std::fs::read_to_string(document)?,
        "caller body, not a sample"
    );
    assert_eq!(
        fixture.read("settings.json")?["opaque"],
        json!({ "keep": [2, "x"] })
    );
    assert_eq!(
        fixture.read("global.json")?["opaque"],
        json!({ "keep": "global" })
    );
    assert!(!Fixture::bootstrap(&host)?.events.is_empty());
    assert_eq!(host.diagnostics.delivered_count(), 1);
    Ok(())
}

#[test]
fn corrupt_existing_settings_is_not_regenerated_or_sample_seeded() -> TestResult {
    let fixture = Fixture::new()?;
    let path = fixture.config.join("settings.json");
    std::fs::write(&path, b"{broken caller JSON")?;
    let result = demo_documents::read_or_create(fixture.directory.path(), &fixture.config);
    assert!(matches!(result, Err(WorkspaceStartupError::Json { .. })));
    assert_eq!(std::fs::read(path)?, b"{broken caller JSON");
    assert!(!fixture.directory.path().join("document.md").exists());
    Ok(())
}

#[test]
fn new_demo_documents_are_noclobber_on_reentry() -> TestResult {
    let fixture = Fixture::new()?;
    demo_documents::read_or_create(fixture.directory.path(), &fixture.config)?;
    let document = fixture.directory.path().join("document.md");
    std::fs::write(&document, "new caller text")?;
    let settings_bytes = std::fs::read(fixture.config.join("settings.json"))?;
    demo_documents::read_or_create(fixture.directory.path(), &fixture.config)?;
    assert_eq!(std::fs::read_to_string(document)?, "new caller text");
    assert_eq!(
        std::fs::read(fixture.config.join("settings.json"))?,
        settings_bytes
    );
    Ok(())
}

#[test]
fn wrong_typed_existing_documents_do_not_fallback_to_defaults() -> TestResult {
    let fixture = Fixture::new()?;
    let value = json!({ "workspace": { "open_tabs": 42, "active_tab_idx": null }, "keep": true });
    fixture.write("settings.json", &value)?;
    fixture.write("global.json", &global())?;
    let before = std::fs::read(fixture.config.join("settings.json"))?;
    assert!(matches!(
        demo_documents::read_or_create(fixture.directory.path(), &fixture.config),
        Err(WorkspaceStartupError::Admission(_))
    ));
    assert_eq!(std::fs::read(fixture.config.join("settings.json"))?, before);
    Ok(())
}

#[cfg(unix)]
#[test]
fn demo_settings_symlink_is_refused_before_save_or_bootstrap() -> TestResult {
    let fixture = Fixture::new()?;
    let outside = fixture.directory.path().join("caller-owned.json");
    std::fs::write(&outside, b"outside sentinel")?;
    std::os::unix::fs::symlink(&outside, fixture.config.join("settings.json"))?;
    assert!(demo_documents::read_or_create(fixture.directory.path(), &fixture.config).is_err());
    assert_eq!(std::fs::read(outside)?, b"outside sentinel");
    Ok(())
}
