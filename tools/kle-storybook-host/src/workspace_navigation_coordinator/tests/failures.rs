use super::{
    outer_state::OuterState,
    support::{
        RegistrySnapshot, TestResult, assert_io_error, existing_documents, hit, reversed, with_fs,
        write,
    },
};
use crate::{WorkspaceNavigationCoordinator as Coordinator, WorkspaceViewMode as Mode};
use std::{fs, path::Path};

#[test]
fn both_routes_preserve_hosts_and_report_exact_real_io_errors() -> TestResult {
    with_fs(|root| {
        let invalid = write(root, "invalid.unknown", &[0xff, 0xfe])?;
        let directory = root.join("folder");
        fs::create_dir(&directory)?;
        for path in [&invalid, &directory] {
            assert_candidate_routes(root, path)?;
        }
        Ok(())
    })
}

fn assert_candidate_routes(root: &Path, path: &Path) -> TestResult {
    let before = candidate_bytes(path)?;
    for mode in [Mode::PreviewOnly, Mode::CodeOnly, Mode::Split] {
        assert_loaded_route(root, path, mode, false)?;
        assert_loaded_route(root, path, mode, true)?;
    }
    assert_empty_route(path, false)?;
    assert_empty_route(path, true)?;
    assert_eq!(candidate_bytes(path)?, before);
    Ok(())
}

fn candidate_bytes(path: &Path) -> TestResult<Option<Vec<u8>>> {
    if path.is_file() {
        Ok(Some(fs::read(path)?))
    } else {
        assert_eq!(fs::read_dir(path)?.count(), 0);
        Ok(None)
    }
}

fn assert_loaded_route(root: &Path, path: &Path, mode: Mode, markdown: bool) -> TestResult {
    let mut loaded = existing_documents(root)?;
    loaded
        .coordinator
        .select_markdown_hit(&hit(&loaded.second, 11, reversed(2, 0)), false)?;
    loaded.coordinator.set_active_view_mode(mode);
    loaded.coordinator.set_search_modal_open(true);
    let hosts = [loaded.first_host.clone(), loaded.second_host.clone()];
    let before = RegistrySnapshot::capture(&loaded.coordinator, &hosts);
    assert_route_error(&mut loaded.coordinator, path, markdown)?;
    before.assert_unchanged(&mut loaded.coordinator)?;
    loaded.assert_disk_unchanged()?;
    Ok(())
}

fn assert_empty_route(path: &Path, markdown: bool) -> TestResult {
    let mut coordinator = Coordinator::new();
    coordinator.set_search_modal_open(true);
    let before = RegistrySnapshot::capture(&coordinator, &[]);
    assert_route_error(&mut coordinator, path, markdown)?;
    before.assert_unchanged(&mut coordinator)?;
    Ok(())
}

fn assert_route_error(coordinator: &mut Coordinator, path: &Path, markdown: bool) -> TestResult {
    let canonical = fs::canonicalize(path)?;
    let expected = fs::read_to_string(&canonical)
        .err()
        .ok_or("expected read error")?;
    let outer = OuterState::capture(coordinator);
    let result = if markdown {
        coordinator.select_markdown_hit(&hit(path, 23, reversed(usize::MAX, 0)), true)
    } else {
        coordinator.select_filename(path, true)
    };
    assert_io_error(result, path, &canonical, &expected)?;
    outer.assert_action(coordinator, markdown.then_some(23));
    Ok(())
}
