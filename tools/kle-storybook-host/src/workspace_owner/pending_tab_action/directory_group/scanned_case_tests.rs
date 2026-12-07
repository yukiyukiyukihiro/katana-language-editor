use super::persisted_test_support::assert_created_group;
use crate::{
    ActiveDocumentView, WorkspaceScanOptions, WorkspaceSearchEntry, WorkspaceSearchScanner,
    WorkspaceTabOutcome, workspace_owner::tests::fixture::Fixture,
};
use std::{fs, path::Path, path::PathBuf};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct ScannedDirectory {
    selected: PathBuf,
    members: Vec<PathBuf>,
    excluded: Vec<PathBuf>,
}

#[test]
fn storybook_host_scans_selected_directory_from_real_disk_before_group_creation() -> TestResult {
    let mut fixture = Fixture::new(Some(0), true)?;
    let ScannedDirectory {
        selected,
        members,
        excluded,
    } = prepare_workspace(&fixture)?;
    let before = (
        fixture.owner.view().groups.groups().to_vec(),
        fixture.disk()?,
    );
    assert!(
        fixture
            .owner
            .queue_tab_group_creation_many(selected.clone(), members.clone())
    );
    assert_eq!(fixture.owner.view().groups.groups(), before.0);
    assert_eq!(fixture.disk()?, before.1);
    assert_creation(&mut fixture, members, excluded)
}

fn prepare_workspace(fixture: &Fixture) -> TestResult<ScannedDirectory> {
    let selected = fixture.directory.path().join("Resolved");
    let nested = selected.join("00-nested");
    let sibling = fixture.directory.path().join("Sibling");
    fs::create_dir_all(&nested)?;
    fs::create_dir(&sibling)?;
    let paths = [
        nested.join("02-nested.md"),
        selected.join("01-first.md"),
        selected.join("03-note.txt"),
        sibling.join("sibling.md"),
    ];
    for path in &paths {
        fs::write(path, "storybook host\n")?;
    }
    let snapshot =
        WorkspaceSearchScanner::scan(fixture.directory.path(), &WorkspaceScanOptions::default())?;
    let entry = find_directory(&snapshot.tree, &selected).ok_or("selected directory")?;
    let members = entry.markdown_descendants().ok_or("directory entry")?;
    assert_eq!(members, paths[..2].to_vec());
    Ok(ScannedDirectory {
        selected,
        members,
        excluded: paths[2..].to_vec(),
    })
}

fn assert_creation(
    fixture: &mut Fixture,
    members: Vec<PathBuf>,
    excluded: Vec<PathBuf>,
) -> TestResult {
    assert!(excluded.iter().all(|path| !members.contains(path)));
    let outcome = fixture
        .owner
        .apply_pending_tab_action()?
        .ok_or("pending action")?;
    let WorkspaceTabOutcome::Creation(created) = outcome else {
        return Err("expected group creation".into());
    };
    created.outcome.dispatch.save_before_open?;
    assert_eq!(created.outcome.dispatch.to_open, members);
    assert_eq!(created.outcome.dispatch.enqueued, members[1..]);
    assert!(matches!(
        fixture.owner.view().active,
        ActiveDocumentView::Text { ref path, .. } if path == &members[0]
    ));
    assert_eq!(fixture.owner.view().pending, members[1..]);
    assert_created_group(fixture, &created.outcome.group_id, &members)
}

fn find_directory<'a>(
    entries: &'a [WorkspaceSearchEntry],
    path: &Path,
) -> Option<&'a WorkspaceSearchEntry> {
    entries.iter().find_map(|entry| match entry {
        WorkspaceSearchEntry::File(_) => None,
        WorkspaceSearchEntry::Directory { path: current, .. } if current == path => Some(entry),
        WorkspaceSearchEntry::Directory { children, .. } => find_directory(children, path),
    })
}
