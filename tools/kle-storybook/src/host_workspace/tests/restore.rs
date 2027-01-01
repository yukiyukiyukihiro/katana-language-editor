use super::{Fixture, TestResult, global, settings};
use kle_storybook_host::{ActiveDocumentView, BootstrapEvent, BootstrapParse, BootstrapSource};
use serde_json::json;

#[test]
fn app_input_uses_real_state_file_and_preserves_unloaded_records() -> TestResult {
    let fixture = Fixture::new()?;
    let paths: Vec<_> = ["a.md", "b.md"]
        .iter()
        .map(|name| fixture.directory.path().join(name))
        .collect();
    for path in &paths {
        std::fs::write(path, "literal source")?;
    }
    fixture.write("settings.json", &settings(fixture.directory.path(), &paths))?;
    fixture.write("global.json", &global())?;
    fixture.session(&json!({ "version": 2, "tabs": [
        { "path": paths[0], "pinned": true }, { "path": paths[1], "pinned": false }
    ], "active_path": paths[1], "expanded_directories": [], "groups": [] }))?;
    let host = fixture.start(Vec::new())?;
    let lifecycle = host.workspace.as_ref().ok_or("workspace")?;
    let owner = lifecycle.owner.try_borrow()?;
    let view = owner.view();
    assert!(matches!(&view.active, ActiveDocumentView::Text { path, .. } if path == &paths[1]));
    assert!(!view.documents[0].loaded);
    assert!(view.documents[0].pinned);
    assert_state_events(&Fixture::bootstrap(&host)?.events);
    assert!(lifecycle.effects.drain().is_empty());
    Ok(())
}

fn assert_state_events(events: &[BootstrapEvent]) {
    assert!(
        events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Source(BootstrapSource::State)))
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Parse(BootstrapParse::V2)))
    );
    assert!(
        events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::FinalSave(_)))
    );
}

#[test]
fn restore_disabled_does_not_read_broken_existing_session() -> TestResult {
    let fixture = Fixture::new()?;
    let mut value = settings(fixture.directory.path(), &[]);
    value["workspace"]["restore_session"] = json!(false);
    fixture.write("settings.json", &value)?;
    fixture.write("global.json", &global())?;
    let state = fixture.state_path()?;
    std::fs::create_dir_all(state.parent().ok_or("parent")?)?;
    let original = b"broken session must not be parsed";
    std::fs::write(&state, original)?;
    let host = fixture.start(Vec::new())?;
    let lifecycle = host.workspace.as_ref().ok_or("workspace")?;
    assert_eq!(
        lifecycle.owner.try_borrow()?.view().active,
        ActiveDocumentView::None
    );
    assert!(
        !Fixture::bootstrap(&host)?
            .events
            .iter()
            .any(|event| matches!(
                event,
                BootstrapEvent::StateRead { .. } | BootstrapEvent::Parse(_)
            ))
    );
    assert_eq!(std::fs::read(&state)?, original);
    Ok(())
}

#[test]
fn caller_cache_snapshot_migrates_through_actual_store_without_new_cache_engine() -> TestResult {
    let fixture = Fixture::new()?;
    fixture.write("settings.json", &settings(fixture.directory.path(), &[]))?;
    fixture.write("global.json", &global())?;
    let raw =
        r#"{ "version":2, "tabs":[], "active_path":null, "expanded_directories":[], "groups":[] }"#;
    let key = format!("workspace_tabs:{}", fixture.directory.path().display());
    let host = fixture.start(vec![(key, raw.into())])?;
    assert!(
        Fixture::bootstrap(&host)?
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Source(BootstrapSource::Cache)))
    );
    assert!(
        Fixture::bootstrap(&host)?
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::CacheMigration(_)))
    );
    assert_eq!(std::fs::read(fixture.state_path()?)?, raw.as_bytes());
    assert_eq!(
        fixture.read("settings.json")?["opaque"],
        json!({ "keep": [2, "x"] })
    );
    Ok(())
}
