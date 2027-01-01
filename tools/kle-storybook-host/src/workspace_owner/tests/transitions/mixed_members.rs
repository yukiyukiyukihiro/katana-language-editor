use super::super::save_expectations;
use super::{C_SLOT, D_SLOT, Fixture, GROUP_ADD, TestResult};
use crate::{
    ActiveDocumentView, AppGroupStore, BootstrapClipboard, BootstrapEvent, BootstrapParse,
    CallerOwnedDocuments, GroupDocumentAddReport, TextAccessPolicy, WorkspaceBootstrap,
    WorkspaceBootstrapInput, WorkspaceSaveInput,
};
use serde_json::json;
use std::{fs, path::PathBuf};

#[test]
fn add_group_with_mixed_members_opens_only_unopened_in_order() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let members = mixed_members(&fixture);
    let added = fixture.owner.add_group_and_open("g", members.clone())?;
    assert_mixed_group(&mut fixture, "g", &members, added.outcome)
}

#[test]
fn create_group_with_mixed_members_opens_only_unopened_in_order() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let members = mixed_members(&fixture);
    let created =
        fixture
            .owner
            .create_group_and_open("Mixed".into(), "#445566".into(), members.clone())?;
    assert_eq!(fixture.owner.view().groups.groups().len(), 1);
    assert_mixed_group(
        &mut fixture,
        &created.outcome.group_id,
        &members,
        created.outcome.dispatch,
    )
}

#[test]
fn restart_prunes_unopened_group_member() -> TestResult {
    assert_mixed_restart(false)
}

#[test]
fn restart_retains_group_member_after_pending_open() -> TestResult {
    assert_mixed_restart(true)
}

fn assert_mixed_restart(process_pending: bool) -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let members = mixed_members(&fixture);
    let added = fixture.owner.add_group_and_open("g", members.clone())?;
    assert_eq!(added.outcome.enqueued, members[2..]);
    assert_saved_group(&fixture, "g", &members)?;
    let expected = if process_pending {
        let poll = fixture.owner.poll_pending_document_open()?;
        assert_eq!(poll.outcome.popped.as_ref(), Some(&members[2]));
        &members[..]
    } else {
        &members[..2]
    };
    let restarted = WorkspaceBootstrap::restore(restart_input(&fixture)?)?;
    assert!(
        restarted
            .report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Parse(BootstrapParse::V2)))
    );
    assert_restarted_group(&restarted, expected)
}

fn assert_restarted_group(restarted: &WorkspaceBootstrap, expected: &[PathBuf]) -> TestResult {
    let view = restarted.owner.view();
    let group = view
        .groups
        .groups()
        .iter()
        .find(|group| group.id == "g")
        .ok_or("rehydrated group is missing")?;
    let paths = expected
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group.members, paths);
    assert!(view.pending.is_empty());
    // 欠落した前方タブを除いた後も、原典は保存時の選択番号を使う。
    assert!(
        matches!(view.active, ActiveDocumentView::Text { ref path, .. } if Some(path) == expected.last())
    );
    for path in expected {
        assert!(view.documents.iter().any(|doc| doc.path == *path));
    }
    assert_eq!(view.documents.len(), expected.len() + 1);
    Ok(())
}

fn restart_input(fixture: &Fixture) -> TestResult<WorkspaceBootstrapInput> {
    let mut settings: serde_json::Value =
        serde_json::from_slice(&fs::read(fixture.directory.path().join("settings.json"))?)?;
    settings["workspace"]["restore_session"] = json!(true);
    settings["workspace"]["open_workspace_in_tabs"] = json!(true);
    settings["workspace"]["last_workspace"] = json!(fixture.directory.path());
    let global = serde_json::from_slice(&fs::read(fixture.directory.path().join("global.json"))?)?;
    Ok(WorkspaceBootstrapInput {
        documents: CallerOwnedDocuments::try_from_complete_documents(settings, global)?,
        store: AppGroupStore::new(
            fixture.directory.path().join("settings.json"),
            fixture.directory.path().join("global.json"),
        ),
        workspace: WorkspaceSaveInput {
            root: Some(fixture.directory.path().to_owned()),
            ..Default::default()
        },
        policy: TextAccessPolicy { read_only: false },
        persistent_snapshot: Vec::new(),
        clipboard: BootstrapClipboard::Disabled,
    })
}

fn mixed_members(fixture: &Fixture) -> Vec<PathBuf> {
    [0, C_SLOT, D_SLOT]
        .map(|slot| fixture.paths[slot].clone())
        .into()
}

fn assert_mixed_group(
    fixture: &mut Fixture,
    id: &str,
    members: &[PathBuf],
    dispatch: GroupDocumentAddReport,
) -> TestResult {
    assert_group_saves(&dispatch)?;
    assert_eq!(dispatch.to_open, members[1..]);
    assert_eq!(dispatch.enqueued, members[2..]);
    let view = fixture.owner.view();
    let group = view
        .groups
        .groups()
        .iter()
        .find(|group| group.id == id)
        .ok_or("mixed group is missing")?;
    let expected = members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group.members, expected);
    assert_saved_group(fixture, id, members)?;
    fixture.expected = GROUP_ADD;
    fixture.unchanged_hosts()
}

fn assert_group_saves(dispatch: &GroupDocumentAddReport) -> TestResult {
    save_expectations::unregistered(&dispatch.save_before_open)?;
    let foreground = dispatch.first.as_ref().ok_or("missing foreground open")?;
    let saved = foreground
        .append_save
        .as_ref()
        .ok_or("missing append save")?;
    save_expectations::unregistered(saved)
}

fn assert_saved_group(fixture: &Fixture, id: &str, members: &[PathBuf]) -> TestResult {
    let root = fixture.directory.path();
    let session_path = fixture.owner.context.store.workspace_state_path(root)?;
    let session = save_expectations::read(session_path)?;
    let group = session["groups"]
        .as_array()
        .ok_or("missing persisted groups")?
        .iter()
        .find(|group| group["id"] == id)
        .ok_or("missing persisted group")?;
    assert_eq!(group["members"], json!(members));
    assert_eq!(session["active_path"], json!(fixture.paths[C_SLOT]));
    let tabs = session["tabs"].as_array().ok_or("missing persisted tabs")?;
    let actual = tabs
        .iter()
        .map(|tab| tab["path"].clone())
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        [0, 1, 2, C_SLOT].map(|slot| json!(fixture.paths[slot]))
    );
    Ok(())
}
