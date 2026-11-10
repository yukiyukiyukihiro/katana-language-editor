use super::{TestResult, fixture::Fixture, literals::FIRST_SLOT};
use crate::{AppGroupStore, WorkspaceBootstrapReport};
use crate::{BootstrapEvent, BootstrapSource, WorkspaceBootstrap};
use serde_json::{Value, json};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

#[test]
fn d3_v2_absent_active_and_missing_active_path_choose_first_without_research() -> TestResult {
    for active in [Value::Null, json!("/missing-active")] {
        let f = Fixture::new()?;
        let session = json!({"version":0,"tabs":[{"path":f.a,"pinned":true},
            {"path":f.b,"pinned":false}],"active_path":active});
        f.state(&session.to_string())?;
        let output = WorkspaceBootstrap::restore(f.input()?)?;
        let view = output.owner.view();
        assert_eq!(view.raw_active_index, Some(FIRST_SLOT));
        assert_eq!(
            view.documents.iter().map(|d| d.loaded).collect::<Vec<_>>(),
            vec![true, false]
        );
        assert!(view.workspace.expanded_directories.is_empty());
        assert!(view.groups.groups().is_empty());
    }
    Ok(())
}

#[test]
fn d3_virtual_and_missing_paths_obey_exists_without_special_exemption() -> TestResult {
    let f = Fixture::new()?;
    f.state(&json!({"tabs":["Katana://Guide",f.missing],"active_idx":1}).to_string())?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert!(output.owner.view().documents.is_empty());
    let exists: Vec<_> = output
        .report
        .events
        .iter()
        .filter_map(|e| match e {
            BootstrapEvent::Exists { exists, .. } => Some(*exists),
            _ => None,
        })
        .collect();
    assert_eq!(exists, vec![false, false]);
    Ok(())
}

#[test]
fn d3_invalid_utf8_state_reads_as_error_then_migrates_valid_cache() -> TestResult {
    let f = Fixture::new()?;
    f.state("placeholder")?;
    let path = f.store().workspace_state_path(&f.root)?;
    fs::write(path, [u8::MAX])?;
    let mut input = f.input()?;
    input.persistent_snapshot.push((
        super::super::source::cache_key(&f.root),
        f.legacy(None).to_string(),
    ));
    let output = WorkspaceBootstrap::restore(input)?;
    assert_read_invalid_data(&output.report);
    assert_eq!(output.owner.view().documents.len(), 2);
    Ok(())
}

fn assert_read_invalid_data(report: &WorkspaceBootstrapReport) {
    assert!(
        matches!(report.events.first(),Some(BootstrapEvent::StateRead { result: Err(error), .. }) if error.kind() == ErrorKind::InvalidData)
    );
    assert!(
        report
            .events
            .iter()
            .any(|e| matches!(e, BootstrapEvent::Source(BootstrapSource::Cache)))
    );
}

#[test]
fn d3_unresolvable_state_path_records_error_and_continues_cache() -> TestResult {
    let f = Fixture::new()?;
    let mut input = f.input()?;
    input.store = AppGroupStore::new(PathBuf::new(), f.directory.path().join("global.json"));
    input.persistent_snapshot.push((
        super::super::source::cache_key(&f.root),
        f.legacy(None).to_string(),
    ));
    let output = WorkspaceBootstrap::restore(input)?;
    assert!(
        matches!(output.report.events.first(),Some(BootstrapEvent::StateRead { result: Err(error), .. }) if error.kind() == ErrorKind::InvalidInput)
    );
    assert_eq!(output.owner.view().documents.len(), 2);
    assert!(output.owner.view().settings_save_error.is_some());
    Ok(())
}

#[test]
fn d3_normal_retain_push_removes_only_target_duplicates() -> TestResult {
    let mut f = Fixture::new()?;
    f.global["persisted"] = json!([f.root, "/keep", f.root, "/keep"]);
    f.global["histories"] = json!([f.root, "/old", f.root]);
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    let global = output.owner.view().settings.global();
    assert_eq!(global["persisted"], json!(["/keep", "/keep", f.root]));
    assert_eq!(global["histories"], json!(["/old", f.root]));
    Ok(())
}
