use super::{
    outer_state::OuterState,
    support::{
        RegistrySnapshot, TestResult, assert_io_error, existing_documents, hit, reversed, with_fs,
    },
};
use crate::{Activation, WorkspaceNavigationCoordinator as Coordinator, WorkspaceViewMode as Mode};
use std::{fs, path::Path};

#[test]
fn markdown_failure_fallback_covers_each_active_mode_and_empty_state() -> TestResult {
    with_fs(|root| {
        for mode in [Mode::PreviewOnly, Mode::CodeOnly, Mode::Split] {
            assert_loaded_missing(root, mode)?;
        }
        let mut coordinator = Coordinator::new();
        coordinator.set_search_modal_open(true);
        let before = RegistrySnapshot::capture(&coordinator, &[]);
        assert_missing_routes(&mut coordinator, &root.join("no-active.md"))?;
        before.assert_unchanged(&mut coordinator)?;
        Ok(())
    })
}

fn assert_loaded_missing(root: &Path, mode: Mode) -> TestResult {
    let mut loaded = existing_documents(root)?;
    loaded
        .coordinator
        .select_markdown_hit(&hit(&loaded.second, 11, 0..0), false)?;
    loaded.coordinator.set_active_view_mode(mode);
    loaded.coordinator.set_search_modal_open(true);
    let hosts = [loaded.first_host.clone(), loaded.second_host.clone()];
    let before = RegistrySnapshot::capture(&loaded.coordinator, &hosts);
    assert_missing_routes(&mut loaded.coordinator, &root.join("missing.md"))?;
    before.assert_unchanged(&mut loaded.coordinator)?;
    loaded.assert_disk_unchanged()
}

fn assert_missing_routes(coordinator: &mut Coordinator, path: &Path) -> TestResult {
    let expected = fs::canonicalize(path)
        .err()
        .ok_or("expected canonicalize error")?;
    let before = OuterState::capture(coordinator);
    let active = coordinator.active_path().map(Path::to_owned);
    let count = coordinator.open_count();
    assert_eq!(
        coordinator.select_filename(path, true)?,
        Activation::Missing
    );
    before.assert_unchanged(coordinator);
    assert_eq!(coordinator.active_path(), active.as_deref());
    assert_eq!(coordinator.open_count(), count);
    let result = coordinator.select_markdown_hit(&hit(path, usize::MAX, reversed(9, 1)), true);
    assert_io_error(result, path, path, &expected)?;
    before.assert_action(coordinator, Some(usize::MAX));
    assert!(!path.try_exists()?);
    Ok(())
}

#[test]
fn registry_snapshot_inspection_preserves_modal_modes_and_line() -> TestResult {
    with_fs(|root| {
        let mut loaded = existing_documents(root)?;
        loaded
            .coordinator
            .select_markdown_hit(&hit(&loaded.second, 37, 0..0), false)?;
        loaded.coordinator.set_active_view_mode(Mode::Split);
        loaded.coordinator.set_search_modal_open(true);
        fs::remove_file(&loaded.first)?;
        let hosts = [loaded.first_host.clone(), loaded.second_host.clone()];
        let before = RegistrySnapshot::capture(&loaded.coordinator, &hosts);
        let outer = OuterState::capture(&loaded.coordinator);
        before.assert_unchanged(&mut loaded.coordinator)?;
        outer.assert_unchanged(&loaded.coordinator);
        assert!(!loaded.first.try_exists()?);
        assert_eq!(fs::read(&loaded.second)?, b"beta");
        Ok(())
    })
}
