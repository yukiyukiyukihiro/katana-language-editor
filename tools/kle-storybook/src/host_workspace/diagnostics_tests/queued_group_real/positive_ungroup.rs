#![cfg(test)]

use super::{Scenario, TestResult, queue_ungroup};
use crate::host_types_runtime::host_workspace::diagnostics::DiagnosticRecord;
use kle_storybook_host::{AppGroupStore, GroupLifecycleAction};
use serde_json::Value;

#[test]
fn public_root_ungroup_is_queued_then_committed_once_without_closing_document() -> TestResult {
    let directory = tempfile::tempdir()?;
    let root = directory.path().canonicalize()?;
    let mut scenario = Scenario::new(&root)?;
    let documents = scenario.document_paths();
    assert!(!documents.is_empty());
    let session_before = saved_session(&root)?;

    queue_ungroup(&mut scenario)?;
    assert_queued_ungroup(&scenario, &root, &documents, &session_before)?;
    let queued = scenario.workspace.effect_records(0);
    assert_single_tab_receipt(&queued)?;

    let (applied, result) = scenario.workspace.advance_ui_pass(&scenario.context);
    result?;
    assert_committed_ungroup(&scenario, &applied, &root, &documents, &session_before)?;

    let (replayed, result) = scenario.workspace.advance_ui_pass(&scenario.context);
    result?;
    assert!(replayed.is_empty());
    assert_eq!(scenario.document_paths(), documents);
    Ok(())
}

fn assert_queued_ungroup(
    scenario: &Scenario,
    root: &std::path::Path,
    documents: &[std::path::PathBuf],
    session_before: &Value,
) -> TestResult {
    assert_eq!(
        scenario
            .workspace
            .owner
            .borrow()
            .pending_group_popup_action(),
        Some(&GroupLifecycleAction::Ungroup {
            id: scenario.group.clone(),
        })
    );
    assert_eq!(scenario.groups().len(), 1);
    assert_eq!(scenario.document_paths(), documents);
    assert_eq!(saved_session(root)?, *session_before);
    assert_eq!(session_tab_paths(session_before)?, documents);
    assert!(
        session_before["groups"]
            .as_array()
            .is_some_and(|groups| groups.iter().any(|group| group["id"] == scenario.group))
    );
    Ok(())
}

fn assert_committed_ungroup(
    scenario: &Scenario,
    records: &[DiagnosticRecord],
    root: &std::path::Path,
    documents: &[std::path::PathBuf],
    session_before: &Value,
) -> TestResult {
    assert!(!scenario.has_pending_group_action());
    assert!(scenario.groups().is_empty());
    assert_eq!(scenario.document_paths(), documents);
    assert_single_tab_receipt(records)?;
    let [DiagnosticRecord::TabEffect { receipt, .. }] = records else {
        return Err("expected exactly one tab operation receipt".into());
    };
    assert!(receipt.group_save_outcome().is_some_and(|operation| {
        operation
            .outcome
            .as_ref()
            .is_ok_and(|report| !report.has_failed())
    }));
    let session_after = saved_session(root)?;
    let mut expected = session_before.clone();
    let groups = expected["groups"]
        .as_array_mut()
        .ok_or("session groups missing")?;
    groups.retain(|group| group["id"] != scenario.group);
    assert_eq!(session_after, expected);
    assert_eq!(session_tab_paths(&session_after)?, documents);
    Ok(())
}

fn assert_single_tab_receipt(records: &[DiagnosticRecord]) -> TestResult {
    let [DiagnosticRecord::TabEffect { receipt, .. }] = records else {
        return Err("expected exactly one tab operation receipt".into());
    };
    assert_eq!(
        receipt.severity(),
        kle_storybook_host::WorkspaceReportSeverity::Observed
    );
    Ok(())
}

fn saved_session(root: &std::path::Path) -> TestResult<Value> {
    let config = root.join(".kle-demo");
    let store = AppGroupStore::new(config.join("settings.json"), config.join("global.json"));
    let path = store.workspace_state_path(root)?;
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

fn session_tab_paths(session: &Value) -> TestResult<Vec<std::path::PathBuf>> {
    session["tabs"]
        .as_array()
        .ok_or("session tabs missing")?
        .iter()
        .map(|tab| {
            tab["path"]
                .as_str()
                .map(std::path::PathBuf::from)
                .ok_or_else(|| "session tab path missing".into())
        })
        .collect()
}
