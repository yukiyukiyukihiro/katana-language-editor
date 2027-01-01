//! Host-only regression coverage for single-file queued group operations.

#![cfg(test)]

use super::TestResult;
use crate::host_types_runtime::host_workspace::{
    WorkspaceLifecycle, diagnostics::DiagnosticRecord,
};
use kle_storybook_host::{TextTabGroup, WorkspaceReportSeverity};
use std::path::PathBuf;
#[path = "queued_group_single_file/persisted.rs"]
mod persisted;

const CREATE_BYTES: &[u8] = b"# queued create\n";
const ADD_BYTES: &[u8] = b"# queued add\n";
type Fixture = (
    tempfile::TempDir,
    WorkspaceLifecycle,
    PathBuf,
    Vec<TextTabGroup>,
    Vec<PathBuf>,
);

#[test]
fn host_queue_tab_group_creation_emits_exact_single_tab_effect_once() -> TestResult {
    let (_directory, workspace, path, groups_before, documents_before) = creation_fixture()?;
    let context = egui::Context::default();
    workspace
        .owner
        .borrow_mut()
        .queue_tab_group_creation(path.clone());
    assert_eq!(
        workspace.owner.borrow().pending_tab_group_creation(),
        Some(path.as_path())
    );
    assert_eq!(groups(&workspace), groups_before);
    assert_eq!(document_paths(&workspace), documents_before);
    assert_eq!(std::fs::read(&path)?, CREATE_BYTES);
    let (records, result) = workspace.advance_ui_pass(&context);
    result?;
    assert_single_tab_effect(&records, WorkspaceReportSeverity::KnownFailure)?;
    assert_creation_applied(&workspace, &path, &groups_before, &documents_before)?;
    persisted::assert_member(&path, &groups(&workspace).last().ok_or("created group")?.id)?;
    persisted::assert_one_shot(&workspace, &context)?;
    persisted::assert_restart(workspace, &path, CREATE_BYTES)?;
    Ok(())
}

#[test]
fn host_queue_tab_group_add_emits_exact_single_tab_effect_once() -> TestResult {
    let ((_directory, workspace, path, groups_before, documents_before), group_id) = add_fixture()?;
    workspace
        .owner
        .borrow_mut()
        .queue_tab_group_add(group_id.clone(), path.clone());
    assert_eq!(
        workspace.owner.borrow().pending_tab_group_add(),
        Some((group_id.as_str(), path.as_path()))
    );
    assert_eq!(groups(&workspace), groups_before);
    assert_eq!(document_paths(&workspace), documents_before);
    assert_eq!(std::fs::read(&path)?, ADD_BYTES);
    let context = egui::Context::default();
    let (records, result) = workspace.advance_ui_pass(&context);
    result?;
    assert_single_tab_effect(&records, WorkspaceReportSeverity::KnownFailure)?;
    assert_add_applied(
        &workspace,
        &path,
        &group_id,
        &groups_before,
        &documents_before,
    )?;
    persisted::assert_member(&path, &group_id)?;
    persisted::assert_one_shot(&workspace, &context)?;
    persisted::assert_restart(workspace, &path, ADD_BYTES)?;
    Ok(())
}

fn creation_fixture() -> TestResult<Fixture> {
    let directory = tempfile::tempdir()?;
    let root = directory.path().canonicalize()?;
    let path = root.join("queued-create.md");
    std::fs::write(&path, CREATE_BYTES)?;
    let mut workspace = WorkspaceLifecycle::demo(&root)?;
    let _ = workspace.constructor_records();
    let groups_before = groups(&workspace);
    let documents_before = document_paths(&workspace);
    Ok((directory, workspace, path, groups_before, documents_before))
}

fn add_fixture() -> TestResult<(Fixture, String)> {
    let directory = tempfile::tempdir()?;
    let root = directory.path().canonicalize()?;
    let path = root.join("queued-add.md");
    std::fs::write(&path, ADD_BYTES)?;
    let mut workspace = WorkspaceLifecycle::demo(&root)?;
    let first = document_paths(&workspace)
        .into_iter()
        .next()
        .ok_or("demo document")?;
    workspace
        .owner
        .borrow_mut()
        .create_group_and_open("Group".into(), "#4A90D9".into(), vec![first])?
        .binding_epoch?;
    let groups_before = groups(&workspace);
    let group_id = groups_before.last().ok_or("created group")?.id.clone();
    let documents_before = document_paths(&workspace);
    let _ = workspace.constructor_records();
    Ok((
        (directory, workspace, path, groups_before, documents_before),
        group_id,
    ))
}

fn groups(workspace: &WorkspaceLifecycle) -> Vec<kle_storybook_host::TextTabGroup> {
    workspace.owner.borrow().view().groups.groups().to_vec()
}

fn document_paths(workspace: &WorkspaceLifecycle) -> Vec<PathBuf> {
    workspace
        .owner
        .borrow()
        .view()
        .documents
        .iter()
        .map(|document| document.path.clone())
        .collect()
}

fn assert_single_tab_effect(
    records: &[DiagnosticRecord],
    expected: WorkspaceReportSeverity,
) -> TestResult {
    let [DiagnosticRecord::TabEffect { frame, receipt }] = records else {
        return Err("expected exactly one TabEffect record".into());
    };
    assert_eq!(*frame, 0);
    assert_eq!(receipt.severity(), expected, "{receipt:?}");
    Ok(())
}

fn assert_creation_applied(
    workspace: &WorkspaceLifecycle,
    path: &std::path::Path,
    groups_before: &[kle_storybook_host::TextTabGroup],
    documents_before: &[PathBuf],
) -> TestResult {
    assert!(
        workspace
            .owner
            .borrow()
            .pending_tab_group_creation()
            .is_none()
    );
    assert_eq!(std::fs::read(path)?, CREATE_BYTES);
    let mut expected_documents = documents_before.to_vec();
    expected_documents.push(path.to_path_buf());
    assert_eq!(document_paths(workspace), expected_documents);
    let actual_groups = groups(workspace);
    assert_eq!(actual_groups.len(), groups_before.len() + 1);
    assert_eq!(&actual_groups[..groups_before.len()], groups_before);
    let created = actual_groups.last().ok_or("created group")?;
    assert_eq!(
        workspace.owner.borrow().pending_inline_rename_group(),
        Some(created.id.as_str())
    );
    assert_eq!(created.name, "");
    assert_eq!(created.color_hex, "#4A90D9");
    assert_eq!(created.members, vec![path.to_string_lossy().into_owned()]);
    Ok(())
}

fn assert_add_applied(
    workspace: &WorkspaceLifecycle,
    path: &std::path::Path,
    group_id: &str,
    groups_before: &[kle_storybook_host::TextTabGroup],
    documents_before: &[PathBuf],
) -> TestResult {
    assert!(workspace.owner.borrow().pending_tab_group_add().is_none());
    assert_eq!(std::fs::read(path)?, ADD_BYTES);
    let mut expected_documents = documents_before.to_vec();
    expected_documents.push(path.to_path_buf());
    assert_eq!(document_paths(workspace), expected_documents);
    let mut expected_groups = groups_before.to_vec();
    let group = expected_groups
        .iter_mut()
        .find(|group| group.id == group_id)
        .ok_or("queued group")?;
    group.members.push(path.to_string_lossy().into_owned());
    assert_eq!(groups(workspace), expected_groups);
    Ok(())
}
