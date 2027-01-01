use super::{SavedRegistry, assert_raw_paths, value};
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::tests::{TestResult, edit, history, with_fs};
use crate::{FunctionalEditorHost, TextDocumentRegistry, TextTabGroups};
use katana_language_editor::editing::ByteSelection;
use std::path::{Path, PathBuf};

fn seed(registry: &mut TextDocumentRegistry, root: &Path) -> TestResult {
    let host = FunctionalEditorHost::with_file(&root.join("c"), true)?;
    registry.records[2].set_content(RecordContent::Text(host));
    for record in &registry.records[..2] {
        edit(explicit_text(record)?, "first", ByteSelection::new(5, 2))?;
        edit(explicit_text(record)?, "second", ByteSelection::new(4, 1))?;
        history(explicit_text(record)?, false)?;
        assert_eq!(
            (
                explicit_text(record)?.state().undo_len,
                explicit_text(record)?.state().redo_len
            ),
            (1, 1)
        );
        assert!(explicit_text(record)?.state().dirty);
    }
    for (slot, record) in registry.records.iter_mut().enumerate() {
        *explicit_text(record)?.effect_error_slot().borrow_mut() = Some(format!("effect-{slot}"));
        record.is_pinned = true;
    }
    let raw = root.join(".").join("queued");
    registry.recently_closed = [
        (raw.clone(), true),
        (raw, false),
        (root.join("queued"), true),
    ]
    .into();
    registry.active = Some(1);
    Ok(())
}

fn roundtrip(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert_eq!(before.text, "first");
    assert_eq!(before.selection, ByteSelection::new(5, 2));
    history(host, true)?;
    let redone = host.state();
    assert_eq!(redone.text, "second");
    assert_eq!(redone.selection, ByteSelection::new(4, 1));
    assert_eq!(redone.revision, before.revision + 1);
    assert_eq!((redone.undo_len, redone.redo_len), (2, 0));
    history(host, false)?;
    let undone = host.state();
    assert_eq!(undone.text, "first");
    assert_eq!(undone.selection, ByteSelection::new(5, 2));
    assert_eq!(undone.revision, before.revision + 2);
    assert_eq!((undone.undo_len, undone.redo_len), (1, 1));
    assert!(redone.dirty && undone.dirty);
    Ok(())
}

#[test]
fn prepare_keeps_all_document_and_effect_rcs_values_history_readonly_and_raw_queue() -> TestResult {
    with_fs(|root| {
        check_state(root, true, "g")?;
        for id in ["g", "unknown", "demo"] {
            check_state(root, false, id)?;
        }
        Ok(())
    })
}

fn check_state(root: &Path, create: bool, id: &str) -> TestResult {
    let (mut registry, paths) = super::super::close::open_four(root)?;
    seed(&mut registry, root)?;
    let saved = SavedRegistry::capture(&registry)?;
    let mut groups = TextTabGroups::new(vec![value("g", "state", "c", true, &[])]);
    let x = root.join("x");
    let members = vec![paths[0].clone(), paths[2].clone(), x.clone(), x.clone()];
    let to_open = if create {
        dispatch(&mut groups, &mut registry, members, true)
    } else {
        groups.prepare_add(id, members, &mut registry)
    };
    assert_raw_paths(&to_open, &[x.clone(), x]);
    saved.assert_preserved(&registry, &[false, true, false, true])?;
    roundtrip(explicit_text(&registry.records[0])?)?;
    roundtrip(explicit_text(&registry.records[1])?)?;
    super::super::support::readonly(explicit_text(&registry.records[2])?)?;
    for (path, bytes) in paths.iter().zip([b"a", b"b", b"c", b"d"]) {
        assert_eq!(std::fs::read(path)?, bytes);
    }
    Ok(())
}

pub(super) fn dispatch(
    groups: &mut TextTabGroups,
    registry: &mut TextDocumentRegistry,
    members: Vec<PathBuf>,
    create: bool,
) -> Vec<PathBuf> {
    if create {
        groups
            .prepare_create("g".into(), "state".into(), "c".into(), members, registry)
            .to_open
    } else {
        groups.prepare_add("g", members, registry)
    }
}
