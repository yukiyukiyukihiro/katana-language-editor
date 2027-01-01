use super::super::{
    outer_state::OuterState,
    support::{RegistrySnapshot, TestResult, assert_io_error, existing_documents, hit},
};
use crate::text_document_registry::registered_test_hosts::RegisteredHosts;
use crate::{
    Activation, FunctionalEditorHost, WorkspaceNavigationCoordinator as Coordinator,
    WorkspaceViewMode as Mode,
};
use std::{cell::RefCell, fs, os::unix::ffi::OsStrExt, path::Path, rc::Rc};

struct SavedEffect {
    host: FunctionalEditorHost,
    slot: Rc<RefCell<Option<String>>>,
    value: Option<String>,
}

fn capture_effects(coordinator: &Coordinator) -> TestResult<Vec<SavedEffect>> {
    let registered = RegisteredHosts::capture(&coordinator.registry)?;
    registered
        .iter()
        .enumerate()
        .map(|(index, registered_host)| {
            let host = registered_host.clone();
            let slot = host.effect_error_slot();
            let value = Some(format!("nonutf8-rejected-effect-{index}"));
            *slot.borrow_mut() = value.clone();
            assert_eq!(registered_host.last_effect_error(), value);
            assert_eq!(host.last_effect_error(), value);
            Ok(SavedEffect { host, slot, value })
        })
        .collect()
}

fn assert_effects(coordinator: &Coordinator, saved: &[SavedEffect]) -> TestResult {
    let registered = RegisteredHosts::capture(&coordinator.registry)?;
    assert_eq!(registered.len(), saved.len());
    for (host, before) in registered.iter().zip(saved) {
        assert!(before.value.as_ref().is_some_and(|value| !value.is_empty()));
        assert!(Rc::ptr_eq(&host.shared(), &before.host.shared()));
        assert!(Rc::ptr_eq(&host.effect_error_slot(), &before.slot));
        assert!(Rc::ptr_eq(&before.host.effect_error_slot(), &before.slot));
        assert_eq!(host.last_effect_error(), before.value);
        assert_eq!(*host.effect_error_slot().borrow(), before.value);
        assert_eq!(*before.slot.borrow(), before.value);
        assert_eq!(before.host.last_effect_error(), before.value);
    }
    Ok(())
}

pub(super) fn assert_rejected(root: &Path, path: &Path) -> TestResult {
    assert_eq!(path.file_name().ok_or("raw name")?.as_bytes(), b"file.\xff");
    assert!(!path.exists());
    assert!(entries(root)?.is_empty());
    for markdown in [false, true] {
        for read_only in [false, true] {
            assert_empty_route(root, path, markdown, read_only)?;
            for mode in [Mode::PreviewOnly, Mode::CodeOnly, Mode::Split] {
                assert_loaded_route(root, path, mode, markdown, read_only)?;
            }
        }
    }
    Ok(())
}

fn assert_empty_route(root: &Path, path: &Path, markdown: bool, read_only: bool) -> TestResult {
    let mut coordinator = Coordinator::new();
    coordinator.set_search_modal_open(true);
    let before = RegistrySnapshot::capture(&coordinator, &[]);
    let effects = capture_effects(&coordinator)?;
    assert_effects(&coordinator, &effects)?;
    let disk = entries(root)?;
    assert_route(&mut coordinator, path, markdown, read_only)?;
    assert_effects(&coordinator, &effects)?;
    before.assert_unchanged(&mut coordinator)?;
    assert_effects(&coordinator, &effects)?;
    assert_eq!(entries(root)?, disk);
    Ok(())
}

fn assert_loaded_route(
    root: &Path,
    path: &Path,
    mode: Mode,
    markdown: bool,
    read_only: bool,
) -> TestResult {
    let mut loaded = existing_documents(root)?;
    loaded
        .coordinator
        .select_markdown_hit(&hit(&loaded.second, 11, 0..0), false)?;
    loaded.coordinator.set_active_view_mode(mode);
    loaded.coordinator.set_search_modal_open(true);
    let hosts = [loaded.first_host.clone(), loaded.second_host.clone()];
    let before = RegistrySnapshot::capture(&loaded.coordinator, &hosts);
    let effects = capture_effects(&loaded.coordinator)?;
    assert_effects(&loaded.coordinator, &effects)?;
    let disk = entries(root)?;
    assert_route(&mut loaded.coordinator, path, markdown, read_only)?;
    assert_effects(&loaded.coordinator, &effects)?;
    before.assert_unchanged(&mut loaded.coordinator)?;
    assert_effects(&loaded.coordinator, &effects)?;
    loaded.assert_disk_unchanged()?;
    assert_eq!(entries(root)?, disk);
    Ok(())
}

fn assert_route(
    coordinator: &mut Coordinator,
    path: &Path,
    markdown: bool,
    read_only: bool,
) -> TestResult {
    let outer = OuterState::capture(coordinator);
    if markdown {
        assert_markdown_error(coordinator, path, read_only)?;
        outer.assert_action(coordinator, Some(23));
    } else {
        assert!(!path.exists());
        assert_eq!(
            coordinator.select_filename(path, read_only)?,
            Activation::Missing
        );
        outer.assert_unchanged(coordinator);
    }
    Ok(())
}

fn assert_markdown_error(
    coordinator: &mut Coordinator,
    path: &Path,
    read_only: bool,
) -> TestResult {
    let expected = fs::canonicalize(path).err().ok_or("raw path resolved")?;
    let result = coordinator.select_markdown_hit(&hit(path, 23, 0..0), read_only);
    assert_raw_error_paths(&result, path)?;
    assert_io_error(result, path, path, &expected)
}

fn assert_raw_error_paths(
    result: &Result<Activation, crate::WorkspaceOpenError>,
    raw: &Path,
) -> TestResult {
    let Err(crate::WorkspaceOpenError::Host {
        attempted_path,
        source: crate::HostError::Storage(crate::StorageError::Io { path, .. }),
    }) = result
    else {
        return Err("expected typed storage I/O error, not unsupported kind".into());
    };
    assert_eq!(
        attempted_path.as_os_str().as_bytes(),
        raw.as_os_str().as_bytes()
    );
    assert_eq!(path.as_os_str().as_bytes(), raw.as_os_str().as_bytes());
    Ok(())
}

fn entries(root: &Path) -> std::io::Result<Vec<std::ffi::OsString>> {
    let mut entries = fs::read_dir(root)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}
