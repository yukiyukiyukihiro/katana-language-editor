use super::{TestResult, fixture::Fixture};
use crate::{BootstrapEvent, BootstrapParse, BootstrapSource, WorkspaceBootstrap};
use serde_json::json;
use std::fs;

#[test]
fn d3_state_wins_and_corrupt_or_empty_state_never_falls_back() -> TestResult {
    for raw in ["", "{broken", r#"{"tabs":false}"#] {
        let mut f = Fixture::new()?;
        f.settings["workspace"]["last_workspace"] = json!(f.root);
        f.settings["workspace"]["open_tabs"] = json!([f.a]);
        f.state(raw)?;
        let mut input = f.input()?;
        input.persistent_snapshot.push((
            super::super::source::cache_key(&f.root),
            f.legacy(None).to_string(),
        ));
        let output = WorkspaceBootstrap::restore(input)?;
        assert_invalid_state(&output, &f);
    }
    Ok(())
}

fn assert_invalid_state(output: &crate::WorkspaceBootstrap, f: &Fixture) {
    assert!(matches!(
        output.report.events.get(1),
        Some(BootstrapEvent::Source(BootstrapSource::State))
    ));
    assert!(
        output
            .report
            .events
            .iter()
            .any(|e| matches!(e, BootstrapEvent::Parse(BootstrapParse::Invalid { .. })))
    );
    assert!(
        !output
            .report
            .events
            .iter()
            .any(|e| matches!(e, BootstrapEvent::CacheMigration(_)))
    );
    assert!(output.owner.view().documents.is_empty());
    assert!(
        output
            .owner
            .view()
            .workspace
            .expanded_directories
            .contains(&f.root.join("caller-expanded"))
    );
}

#[test]
fn d3_cache_first_match_migrates_before_parse_even_temporary() -> TestResult {
    let f = Fixture::new()?;
    let mut input = f.input()?;
    input.workspace.temporary = true;
    let key = super::super::source::cache_key(&f.root);
    input.persistent_snapshot = vec![
        (key.clone(), "not-json".into()),
        (key, f.legacy(None).to_string()),
    ];
    let output = WorkspaceBootstrap::restore(input)?;
    let path = f.store().workspace_state_path(&f.root)?;
    assert_eq!(fs::read_to_string(path)?, "not-json");
    assert!(matches!(
        output.report.events.get(2),
        Some(BootstrapEvent::CacheMigration(_))
    ));
    assert!(matches!(
        output.report.events.get(3),
        Some(BootstrapEvent::Parse(BootstrapParse::Invalid { .. }))
    ));
    assert!(output.owner.view().documents.is_empty());
    Ok(())
}

#[test]
fn d3_restore_false_does_not_read_state_or_cache() -> TestResult {
    let mut f = Fixture::new()?;
    f.settings["workspace"]["restore_session"] = json!(false);
    let session_bytes = f.v2().to_string();
    f.state(&session_bytes)?;
    let mut input = f.input()?;
    input.persistent_snapshot.push((
        super::super::source::cache_key(&f.root),
        f.legacy(None).to_string(),
    ));
    let output = WorkspaceBootstrap::restore(input)?;
    assert!(matches!(
        output.report.events.first(),
        Some(BootstrapEvent::Source(BootstrapSource::Disabled))
    ));
    assert!(!output.report.events.iter().any(|e| matches!(
        e,
        BootstrapEvent::StateRead { .. }
            | BootstrapEvent::CacheMigration(_)
            | BootstrapEvent::Parse(_)
    )));
    assert!(output.owner.view().documents.is_empty());
    assert_eq!(
        fs::read(f.store().workspace_state_path(&f.root)?)?,
        session_bytes.as_bytes()
    );
    let expanded = &output.owner.view().workspace.expanded_directories;
    assert!(expanded.contains(&f.root.join("caller-expanded")));
    Ok(())
}

#[test]
fn d3_state_read_error_records_path_and_uses_cache() -> TestResult {
    let f = Fixture::new()?;
    let path = f.store().workspace_state_path(&f.root)?;
    fs::create_dir_all(&path)?;
    let mut input = f.input()?;
    input.persistent_snapshot.push((
        super::super::source::cache_key(&f.root),
        f.legacy(None).to_string(),
    ));
    let output = WorkspaceBootstrap::restore(input)?;
    assert!(
        matches!(output.report.events.first(), Some(BootstrapEvent::StateRead { path: observed, result: Err(_) }) if observed == &path)
    );
    assert!(matches!(
        output.report.events.get(1),
        Some(BootstrapEvent::Source(BootstrapSource::Cache))
    ));
    assert_eq!(output.owner.view().documents.len(), 2);
    Ok(())
}

#[test]
fn d3_legacy_settings_only_same_workspace_and_expanded_preserved() -> TestResult {
    for same in [false, true] {
        let mut f = Fixture::new()?;
        f.settings["workspace"]["open_tabs"] = json!([f.a, f.b]);
        f.settings["workspace"]["active_tab_idx"] = json!(super::literals::RAW_INDEX);
        if same {
            f.settings["workspace"]["last_workspace"] = json!(f.root);
        }
        let output = WorkspaceBootstrap::restore(f.input()?)?;
        let expected = if same { 2 } else { 0 };
        assert_eq!(output.owner.view().documents.len(), expected);
        assert_eq!(output.owner.view().raw_active_index, same.then_some(1));
        assert!(
            output
                .owner
                .view()
                .workspace
                .expanded_directories
                .contains(&f.root.join("caller-expanded"))
        );
    }
    Ok(())
}

#[test]
fn d3_cache_key_removes_only_one_separator() {
    let root = std::path::Path::new("/workspace//");
    assert_eq!(
        super::super::source::cache_key(root),
        "workspace_tabs:/workspace/"
    );
}
