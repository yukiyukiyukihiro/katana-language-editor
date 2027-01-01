use crate::{WorkspaceSearchEntry, workspace_owner::tests::fixture::Fixture};
use std::{fs, path::PathBuf};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) fn directory_members(paths: &[PathBuf]) -> TestResult<Vec<PathBuf>> {
    WorkspaceSearchEntry::Directory {
        path: PathBuf::new(),
        children: vec![
            WorkspaceSearchEntry::Directory {
                path: PathBuf::new(),
                children: vec![WorkspaceSearchEntry::File(paths[0].clone())],
            },
            WorkspaceSearchEntry::File(paths[1].with_extension("txt")),
            WorkspaceSearchEntry::File(paths[1].clone()),
        ],
    }
    .markdown_descendants()
    .ok_or_else(|| "directory members".into())
}

pub(super) fn queue_creation_without_mutation(
    fixture: &mut Fixture,
    destination: PathBuf,
    members: Vec<PathBuf>,
) -> TestResult<bool> {
    let before_documents = fixture.owner.view().documents;
    let before_active = fixture.owner.view().active;
    let before_disk = fixture.disk()?;

    assert!(fixture.owner.pending_inline_rename_group().is_none());
    let queued = fixture
        .owner
        .queue_tab_group_creation_many(destination, members);
    assert!(fixture.owner.pending_inline_rename_group().is_none());
    assert_eq!(fixture.owner.view().documents, before_documents);
    assert_eq!(fixture.owner.view().active, before_active);
    assert_eq!(fixture.disk()?, before_disk);
    Ok(queued)
}

pub(super) fn assert_created_group(
    fixture: &Fixture,
    group_id: &str,
    members: &[PathBuf],
) -> TestResult {
    let group = fixture
        .owner
        .view()
        .groups
        .groups()
        .iter()
        .find(|group| group.id == group_id)
        .ok_or("created group")?;
    assert_eq!(group.name, "Resolved");
    assert_eq!(group.color_hex, "#4A90D9");
    let expected = members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group.members, expected);
    assert_persisted_group(fixture, group_id, "Resolved", "#4A90D9", members)
}

pub(super) fn assert_persisted_group(
    fixture: &Fixture,
    group_id: &str,
    name: &str,
    color: &str,
    members: &[PathBuf],
) -> TestResult {
    let session_path = fixture
        .owner
        .context
        .store
        .workspace_state_path(fixture.directory.path())?;
    let session: serde_json::Value = serde_json::from_slice(&fs::read(session_path)?)?;
    let group = session["groups"]
        .as_array()
        .ok_or("missing persisted groups")?
        .iter()
        .find(|group| group["id"] == group_id)
        .ok_or("missing persisted group")?;
    assert_eq!(group["name"], name);
    assert_eq!(group["color_hex"], color);
    let expected = members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group["members"], serde_json::json!(expected));
    Ok(())
}
