use super::{TestResult, fixture};
use crate::{Activation, WorkspaceNavigationCoordinator};

#[test]
fn selected_filename_opens_the_actual_document_with_the_hosts_access_policy() -> TestResult {
    for read_only in [false, true] {
        exercise(read_only)?;
    }
    Ok(())
}

fn exercise(read_only: bool) -> TestResult {
    let directory = tempfile::tempdir()?;
    let workspace = fixture::workspace(directory.path());
    let path = directory.path().join("日本語⭐️.md");
    std::fs::write(&path, "# 日本語⭐️\n")?;
    let (_, selection) = fixture::session(&workspace)?
        .project(fixture::REVISION, &fixture::labels(), Some(&workspace))?
        .into_parts();
    let target = selection.targets[0].0.clone();
    let selected = selection
        .resolve_selection(&fixture::event(target))?
        .ok_or("selection")?;
    let mut coordinator = WorkspaceNavigationCoordinator::new();
    coordinator.set_search_modal_open(true);
    assert_eq!(
        coordinator.select_filename(&selected, read_only)?,
        Activation::Opened
    );
    assert!(!coordinator.search_modal_open());
    assert_eq!(coordinator.active_path(), Some(path.as_path()));
    assert_document(&coordinator, read_only)?;
    assert_eq!(std::fs::read_to_string(path)?, "# 日本語⭐️\n");
    Ok(())
}

fn assert_document(coordinator: &WorkspaceNavigationCoordinator, read_only: bool) -> TestResult {
    let state = coordinator.active_host().ok_or("active document")?.state();
    assert_eq!(state.text, "# 日本語⭐️\n");
    assert_eq!(state.read_only, read_only);
    assert!(!state.dirty);
    Ok(())
}
