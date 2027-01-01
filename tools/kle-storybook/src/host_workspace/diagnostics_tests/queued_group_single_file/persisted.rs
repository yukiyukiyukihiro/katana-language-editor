use super::TestResult;
use crate::host_types_runtime::host_workspace::{
    WorkspaceLifecycle, diagnostics::DiagnosticRecord,
};
use egui::Context;
use kle_storybook_host::{
    ActiveDocumentView, AppGroupStore, BootstrapEvent, BootstrapParse, BootstrapSource,
    TextTabGroup,
};
use serde_json::Value;
use std::path::Path;

pub(super) fn assert_member(path: &Path, id: &str) -> TestResult {
    let root = path.parent().ok_or("workspace root")?;
    let config = root.join(".kle-demo");
    let store = AppGroupStore::new(config.join("settings.json"), config.join("global.json"));
    let state = store.workspace_state_path(root)?;
    let session: Value = serde_json::from_slice(&std::fs::read(state)?)?;
    let tabs = session["tabs"].as_array().ok_or("persisted tabs")?;
    let groups = session["groups"].as_array().ok_or("persisted groups")?;
    let group = groups
        .iter()
        .find(|group| group["id"] == id)
        .ok_or("persisted group")?;
    let members = group["members"]
        .as_array()
        .ok_or("persisted group members")?;
    let raw = path.to_str().ok_or("UTF-8 fixture path")?;
    assert_eq!(tabs.iter().filter(|tab| tab["path"] == raw).count(), 1);
    assert_eq!(
        members
            .iter()
            .filter(|member| member.as_str() == Some(raw))
            .count(),
        1
    );
    Ok(())
}

pub(super) fn assert_restart(
    workspace: WorkspaceLifecycle,
    active_path: &Path,
    expected_bytes: &[u8],
) -> TestResult {
    let expected_groups = workspace.owner.borrow().view().groups.groups().to_vec();
    drop(workspace);
    let root = active_path.parent().ok_or("workspace root")?;
    let mut restarted = WorkspaceLifecycle::demo(root)?;
    assert_state_v2(&restarted.constructor_records())?;
    assert_reopened_workspace(&restarted, active_path, &expected_groups, expected_bytes)
}

fn assert_state_v2(records: &[DiagnosticRecord]) -> TestResult {
    let report = records
        .iter()
        .find_map(|record| match record {
            DiagnosticRecord::Bootstrap(report) => Some(report),
            _ => None,
        })
        .ok_or("missing restart bootstrap record")?;
    assert!(
        report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Source(BootstrapSource::State)))
    );
    assert!(
        report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Parse(BootstrapParse::V2)))
    );
    Ok(())
}

fn assert_reopened_workspace(
    workspace: &WorkspaceLifecycle,
    active_path: &Path,
    expected_groups: &[TextTabGroup],
    expected_bytes: &[u8],
) -> TestResult {
    let owner = workspace.owner.borrow();
    let view = owner.view();
    assert_eq!(view.groups.groups(), expected_groups);
    assert!(matches!(
        &view.active,
        ActiveDocumentView::Text { path, .. } if path == active_path
    ));
    assert!(owner.pending_tab_group_creation().is_none());
    assert!(owner.pending_tab_group_add().is_none());
    assert_eq!(std::fs::read(active_path)?, expected_bytes);
    Ok(())
}

pub(super) fn assert_one_shot(workspace: &WorkspaceLifecycle, context: &Context) -> TestResult {
    let (records, result) = workspace.advance_ui_pass(context);
    result?;
    assert!(records.is_empty());
    Ok(())
}
