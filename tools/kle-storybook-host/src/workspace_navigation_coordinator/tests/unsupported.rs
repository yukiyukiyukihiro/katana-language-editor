use super::{
    outer_state::OuterState,
    support::{RegistrySnapshot, TestResult, existing_documents, hit, reversed},
};
use crate::{
    WorkspaceNavigationCoordinator as Coordinator, WorkspaceOpenError,
    WorkspaceUnsupportedKind as Kind, WorkspaceViewMode as Mode,
};
use std::path::Path;

pub(super) fn assert_kind_routes(root: &Path, path: &Path, expected: Kind) -> TestResult {
    for mode in [Mode::PreviewOnly, Mode::CodeOnly, Mode::Split] {
        assert_loaded_routes(root, path, expected, mode)?;
    }
    let mut coordinator = Coordinator::new();
    let before = RegistrySnapshot::capture(&coordinator, &[]);
    assert_rejected(&mut coordinator, path, expected, false);
    assert_rejected(&mut coordinator, path, expected, true);
    before.assert_unchanged(&mut coordinator)?;
    Ok(())
}

fn assert_loaded_routes(root: &Path, path: &Path, expected: Kind, mode: Mode) -> TestResult {
    let mut loaded = existing_documents(root)?;
    let hosts = [loaded.first_host.clone(), loaded.second_host.clone()];
    let before = RegistrySnapshot::capture(&loaded.coordinator, &hosts);
    loaded
        .coordinator
        .select_markdown_hit(&hit(&loaded.second, 11, 0..0), false)?;
    loaded.coordinator.set_active_view_mode(mode);
    assert_rejected(&mut loaded.coordinator, path, expected, false);
    assert_rejected(&mut loaded.coordinator, path, expected, true);
    before.assert_unchanged(&mut loaded.coordinator)?;
    loaded.assert_disk_unchanged()
}

fn assert_rejected(coordinator: &mut Coordinator, path: &Path, expected: Kind, markdown: bool) {
    coordinator.set_search_modal_open(true);
    let outer = OuterState::capture(coordinator);
    let result = if markdown {
        coordinator.select_markdown_hit(&hit(path, 29, reversed(9, 0)), false)
    } else {
        coordinator.select_filename(path, false)
    };
    assert!(matches!(result,
        Err(WorkspaceOpenError::UnsupportedDocumentKind { path: raw, kind })
            if raw == path && kind == expected
    ));
    outer.assert_action(coordinator, markdown.then_some(29));
}
