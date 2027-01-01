use super::super::RegistryPersistentSnapshot;
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::tests::{TestResult, edit, history};
use crate::{Activation, FunctionalEditorHost, TextDocumentRegistry};
use katana_language_editor::editing::ByteSelection;
use std::{fs, path::Path, path::PathBuf};

#[path = "host_state.rs"]
mod host_state;
#[cfg(unix)]
#[path = "non_utf8.rs"]
mod non_utf8;

use super::super::PersistentDocument;

pub(super) fn run_filesystem_snapshot_case(root: &Path) -> TestResult {
    let (mut registry, paths) = open_edited_documents(root)?;
    seed_registry_metadata(&mut registry, &paths)?;
    assert_history_content(explicit_text(&registry.records[0])?)?;
    assert_readonly_rejection(explicit_text(&registry.records[1])?)?;
    let hosts = host_state::capture_hosts(&registry)?;
    let recent = host_state::capture_recent_queue(&registry);
    host_state::assert_recent_values(&recent, &paths);
    host_state::assert_effect_values(&hosts);
    let snapshot = registry.persistent_snapshot();
    assert_snapshot(&snapshot, &paths);
    assert_snapshot_copy_detached(&snapshot, &registry, root, &paths[0]);
    host_state::assert_unchanged(&registry, &hosts, &recent)?;
    assert_files_unchanged(&paths)?;
    Ok(())
}

fn open_edited_documents(root: &Path) -> TestResult<(TextDocumentRegistry, [PathBuf; 2])> {
    let paths = [root.join("first.md"), root.join("second.md")];
    fs::write(&paths[0], "first on disk")?;
    fs::write(&paths[1], "second on disk")?;
    let mut registry = TextDocumentRegistry::new();
    assert_eq!(
        registry.activate_text(&paths[0], false)?,
        Activation::Opened
    );
    assert_eq!(registry.activate_text(&paths[1], true)?, Activation::Opened);
    edit(
        explicit_text(&registry.records[0])?,
        "first edit",
        ByteSelection::new(2, 5),
    )?;
    edit(
        explicit_text(&registry.records[0])?,
        "second edit",
        ByteSelection::new(4, 1),
    )?;
    history(explicit_text(&registry.records[0])?, false)?;
    Ok((registry, paths))
}

fn seed_registry_metadata(registry: &mut TextDocumentRegistry, paths: &[PathBuf; 2]) -> TestResult {
    registry.records[1].is_pinned = true;
    registry
        .records
        .push(crate::text_document_registry::Record::new(
            PathBuf::from("Katana://Guide"),
            RecordContent::Text(explicit_text(&registry.records[1])?.clone()),
            false,
        ));
    registry
        .records
        .push(crate::text_document_registry::Record::new(
            paths[0].clone(),
            RecordContent::Text(explicit_text(&registry.records[0])?.clone()),
            true,
        ));
    registry.active = Some(2);
    registry.recently_closed = vec![
        (paths[1].clone(), true),
        (PathBuf::from("closed.md"), false),
        (paths[1].clone(), false),
    ]
    .into();
    seed_host_effects_and_internal_state(registry)
}

fn seed_host_effects_and_internal_state(registry: &TextDocumentRegistry) -> TestResult {
    for (index, record) in registry.records.iter().enumerate() {
        *explicit_text(record)?.effect_error_slot().borrow_mut() = Some(format!("effect-{index}"));
    }
    let host = explicit_text(&registry.records[0])?;
    host.shared().borrow_mut().pending_save_revision = Some(77);
    assert_eq!(host.allocate_projection_revision()?, 1);
    Ok(())
}

fn assert_history_content(host: &FunctionalEditorHost) -> TestResult {
    assert_eq!(host.state().text, "first edit");
    assert!(host.state().dirty);
    assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
    history(host, false)?;
    assert_eq!(host.state().text, "first on disk");
    history(host, true)?;
    assert_eq!(host.state().text, "first edit");
    history(host, true)?;
    assert_eq!(host.state().text, "second edit");
    history(host, false)?;
    assert_eq!(host.state().text, "first edit");
    Ok(())
}

fn assert_readonly_rejection(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert!(edit(host, "rejected", ByteSelection::new(0, 1)).is_err());
    assert_eq!(host.state(), before);
    Ok(())
}

fn assert_snapshot(snapshot: &RegistryPersistentSnapshot, paths: &[PathBuf; 2]) {
    assert_eq!(snapshot.raw_active_index, Some(2));
    assert_eq!(
        snapshot.documents,
        vec![
            PersistentDocument {
                raw_path: paths[0].clone(),
                pinned: false
            },
            PersistentDocument {
                raw_path: paths[1].clone(),
                pinned: true
            },
            PersistentDocument {
                raw_path: PathBuf::from("Katana://Guide"),
                pinned: false
            },
            PersistentDocument {
                raw_path: paths[0].clone(),
                pinned: true
            },
        ]
    );
}

fn assert_snapshot_copy_detached(
    snapshot: &RegistryPersistentSnapshot,
    registry: &TextDocumentRegistry,
    root: &Path,
    first: &Path,
) {
    let mut detached = snapshot.clone();
    detached.documents[0].raw_path = root.join("changed.md");
    detached.documents[1].pinned = false;
    detached.documents.pop();
    detached.raw_active_index = Some(usize::MAX);
    assert_eq!(registry.records[0].raw_path, first);
    assert!(registry.records[1].is_pinned);
    assert_eq!(registry.records.len(), 4);
    assert_eq!(registry.active, Some(2));
}

fn assert_files_unchanged(paths: &[PathBuf; 2]) -> TestResult {
    assert_eq!(fs::read(&paths[0])?, b"first on disk");
    assert_eq!(fs::read(&paths[1])?, b"second on disk");
    Ok(())
}

#[cfg(unix)]
pub(super) use non_utf8::run_non_utf8_snapshot_case;
