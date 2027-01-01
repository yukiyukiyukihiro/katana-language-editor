use super::super::tests::fixture::Fixture;
use crate::WorkspaceTabOutcome;
use std::{fs, path::PathBuf};

#[path = "workspace_owner_regressions/persistence_restart.rs"]
mod persistence_restart;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn assert_persisted_group(
    fixture: &Fixture,
    id: &str,
    name: &str,
    color: &str,
    members: &[PathBuf],
) -> TestResult {
    let state_path = fixture
        .owner
        .context
        .store
        .workspace_state_path(fixture.directory.path())?;
    let state: serde_json::Value = serde_json::from_slice(&fs::read(state_path)?)?;
    let group = state["groups"]
        .as_array()
        .ok_or("persisted groups")?
        .iter()
        .find(|group| group["id"] == id)
        .ok_or("persisted group")?;
    let members = members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group["name"], name);
    assert_eq!(group["color_hex"], color);
    assert_eq!(group["members"], serde_json::json!(members));
    Ok(())
}

fn assert_opened_without_pending_members(fixture: &Fixture, path: &std::path::Path) {
    let view = fixture.owner.view();
    let active = matches!(
        &view.active,
        crate::ActiveDocumentView::Text {
            path: active_path,
            ..
        }
            if active_path == path
    );
    assert!(active);
    assert!(view.pending.is_empty());
}

fn assert_unregistered(fixture: &Fixture, path: &std::path::Path) {
    let registry = fixture.owner.coordinator.registry_for_owner();
    assert!(
        !fixture
            .owner
            .view()
            .documents
            .iter()
            .any(|document| document.path == path)
    );
    assert!((0..registry.open_count()).all(|slot| {
        registry
            .owner_tab_record(slot)
            .is_none_or(|(_, registered, _)| registered != path)
    }));
}

fn queue_without_mutation(
    fixture: &mut Fixture,
    path: &std::path::Path,
    bytes: &[u8],
    queue: impl FnOnce(&mut Fixture),
) -> TestResult {
    fs::write(path, bytes)?;
    assert_unregistered(fixture, path);
    let before_documents = fixture.owner.view().documents;
    let before_active = fixture.owner.view().active;
    let before_groups = fixture.owner.view().groups.groups().to_vec();
    let before_disk = fixture.disk()?;
    queue(fixture);
    assert_eq!(fixture.owner.view().documents, before_documents);
    assert_eq!(fixture.owner.view().active, before_active);
    assert_eq!(fixture.owner.view().groups.groups(), before_groups);
    assert_eq!(fixture.disk()?, before_disk);
    assert_eq!(fs::read(path)?, bytes);
    Ok(())
}

#[test]
fn public_create_queue_persists_unopened_file_and_requests_inline_rename() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let path = fixture.paths[3].clone();
    let bytes = b"# Unopened create fixture\n";
    queue_without_mutation(&mut fixture, &path, bytes, |fixture| {
        fixture.owner.queue_tab_group_creation(path.clone());
    })?;
    let id = persist_created_group(&mut fixture, &path, bytes)?;
    persistence_restart::assert_group(&fixture, &id, "", "#4A90D9", &[path], bytes)
}

fn persist_created_group(
    fixture: &mut Fixture,
    path: &PathBuf,
    bytes: &[u8],
) -> TestResult<String> {
    assert_eq!(
        fixture.owner.pending_tab_group_creation(),
        Some(path.as_path())
    );
    let outcome = fixture
        .owner
        .apply_pending_tab_action()?
        .ok_or("pending creation")?;
    let WorkspaceTabOutcome::Creation(created) = outcome else {
        return Err("expected group creation".into());
    };
    created.outcome.dispatch.save_before_open?;
    assert_eq!(
        created.outcome.dispatch.to_open.as_slice(),
        std::slice::from_ref(path)
    );
    assert!(created.outcome.dispatch.enqueued.is_empty());
    assert_opened_without_pending_members(fixture, path);
    assert_eq!(fs::read(path)?, bytes);
    assert_created_group(fixture, &created.outcome.group_id, path.clone())?;
    Ok(created.outcome.group_id)
}

fn assert_created_group(fixture: &Fixture, id: &str, path: PathBuf) -> TestResult {
    assert_eq!(fixture.owner.pending_inline_rename_group(), Some(id));
    assert_group(fixture, id, "", "#4A90D9", &[path])
}

#[test]
fn public_add_queue_opens_and_persists_unregistered_file() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let path = fixture.paths[4].clone();
    let bytes = b"# Unopened add fixture\n";
    queue_without_mutation(&mut fixture, &path, bytes, |fixture| {
        fixture.owner.queue_tab_group_add("g".into(), path.clone());
    })?;
    let members = persist_added_group(&mut fixture, &path, bytes)?;
    persistence_restart::assert_group(&fixture, "g", "Group", "#112233", &members, bytes)
}

fn persist_added_group(
    fixture: &mut Fixture,
    path: &PathBuf,
    bytes: &[u8],
) -> TestResult<Vec<PathBuf>> {
    assert_eq!(
        fixture.owner.pending_tab_group_add(),
        Some(("g", path.as_path()))
    );
    let outcome = fixture
        .owner
        .apply_pending_tab_action()?
        .ok_or("pending membership")?;
    let WorkspaceTabOutcome::Membership(added) = outcome else {
        return Err("expected group membership".into());
    };
    added.outcome.save_before_open?;
    assert_eq!(added.outcome.to_open.as_slice(), std::slice::from_ref(path));
    assert!(added.outcome.enqueued.is_empty());
    assert_opened_without_pending_members(fixture, path);
    assert_eq!(fs::read(path)?, bytes);
    let members = vec![fixture.paths[0].clone(), path.clone()];
    assert_group(fixture, "g", "Group", "#112233", &members)?;
    Ok(members)
}

fn assert_group(
    fixture: &Fixture,
    id: &str,
    name: &str,
    color: &str,
    members: &[PathBuf],
) -> TestResult {
    let group = fixture
        .owner
        .view()
        .groups
        .groups()
        .iter()
        .find(|group| group.id == id)
        .ok_or("live group")?;
    assert_eq!(group.name, name);
    assert_eq!(group.color_hex, color);
    let paths = members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group.members, paths);
    assert_persisted_group(fixture, id, name, color, members)
}

#[path = "workspace_owner_regressions/direct_add.rs"]
mod direct_add;
