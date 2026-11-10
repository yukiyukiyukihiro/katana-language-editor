use super::{
    TestResult, TextDocumentRegistry, TextTabGroups, disk, edit, fixture, history, intent, layout,
    with_fs,
};
use crate::FunctionalEditorHost;
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use katana_language_editor::editing::ByteSelection;
use std::path::PathBuf;

pub(super) fn seed(registry: &mut TextDocumentRegistry, paths: &[PathBuf]) -> TestResult {
    let host = FunctionalEditorHost::with_file(&paths[2], true)?;
    registry.records[2].set_content(RecordContent::Text(host));
    for record in &registry.records[..2] {
        let host = explicit_text(record)?;
        edit(host, "日本語⭐️", ByteSelection::new(15, 3))?;
        edit(host, "日本語⭐️!", ByteSelection::new(16, 3))?;
        history(host, false)?;
        assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
        assert!(host.state().dirty);
    }
    for (slot, record) in registry.records.iter().enumerate() {
        *explicit_text(record)?.effect_error_slot().borrow_mut() = Some(format!("effect-{slot}"));
    }
    registry.recently_closed = [
        (PathBuf::from("/q/./a"), true),
        (PathBuf::from("/q/a"), false),
        (PathBuf::from("/q/./a"), false),
    ]
    .into();
    registry.records[1].is_pinned = true;
    registry.records[3].is_pinned = true;
    registry.active = Some(0);
    Ok(())
}

pub(super) fn roundtrip(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert_eq!(before.text, "日本語⭐️");
    assert_eq!(before.selection, ByteSelection::new(15, 3));
    history(host, true)?;
    let redone = host.state();
    assert_eq!(redone.text, "日本語⭐️!");
    assert_eq!(redone.selection, ByteSelection::new(16, 3));
    assert_eq!((redone.undo_len, redone.redo_len), (2, 0));
    assert_eq!(redone.revision, before.revision + 1);
    history(host, false)?;
    let undone = host.state();
    assert_eq!(undone.text, "日本語⭐️");
    assert_eq!(undone.selection, ByteSelection::new(15, 3));
    assert_eq!((undone.undo_len, undone.redo_len), (1, 1));
    assert_eq!(undone.revision, before.revision + 2);
    assert!(redone.dirty && undone.dirty);
    Ok(())
}

#[test]
fn rc_history_effect_dirty_readonly_and_nonempty_queue_survive() -> TestResult {
    with_fs(|root| {
        for (from, to, slots, active) in
            [(0, 4, [1, 3, 2, 0], Some(3)), (1, 1, [1, 3, 0, 2], Some(2))]
        {
            let (mut registry, paths) = fixture(root)?;
            seed(&mut registry, &paths)?;
            let hosts = registry
                .records
                .iter()
                .map(|record| Ok(explicit_text(record)?.clone()))
                .collect::<TestResult<Vec<_>>>()?;
            let saved = super::super::support::capture(&registry)?;
            let queue = registry
                .recently_closed
                .clone()
                .into_iter()
                .collect::<Vec<_>>();
            let mut groups = TextTabGroups::new(vec![]);
            groups.reorder_document(&mut registry, from, to, intent(Some(Some("missing"))))?;
            layout(&registry, &saved, &slots, active)?;
            super::super::support::assert_queue(&registry, &queue);
            roundtrip(&hosts[0])?;
            roundtrip(&hosts[1])?;
            super::super::support::readonly(&hosts[2])?;
            disk(&paths)?;
        }
        Ok(())
    })
}

#[test]
fn deleted_and_externally_changed_files_are_not_read_or_saved() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = fixture(root)?;
        seed(&mut registry, &paths)?;
        std::fs::remove_file(&paths[0])?;
        std::fs::write(&paths[1], b"external-bytes")?;
        let saved = super::super::support::capture(&registry)?;
        let queue = registry
            .recently_closed
            .clone()
            .into_iter()
            .collect::<Vec<_>>();
        assert!(!paths[0].exists());
        assert_eq!(std::fs::read(&paths[1])?, b"external-bytes");
        TextTabGroups::new(vec![]).reorder_document(&mut registry, 0, 4, None)?;
        layout(&registry, &saved, &[1, 3, 2, 0], Some(3))?;
        super::super::support::assert_queue(&registry, &queue);
        assert!(!paths[0].exists());
        assert_eq!(std::fs::read(&paths[1])?, b"external-bytes");
        assert_eq!(std::fs::read(&paths[2])?, b"c");
        assert_eq!(std::fs::read(&paths[3])?, b"d");
        Ok(())
    })
}
