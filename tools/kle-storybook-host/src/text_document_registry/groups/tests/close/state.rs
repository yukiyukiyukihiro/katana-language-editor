use super::super::support::{assert_layout, assert_queue, capture, readonly};
use super::{group_from_paths, open_four};
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::tests::{TestResult, edit, history, with_fs};
use crate::{FunctionalEditorHost, TextDocumentRegistry, TextTabGroups};
use katana_language_editor::editing::ByteSelection;
use std::path::Path;

#[test]
fn closed_and_retained_hosts_keep_all_rcs_effects_values_and_real_history() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = open_four(root)?;
        prepare(&mut registry, root)?;
        let hosts = registry
            .records
            .iter()
            .map(|r| Ok(explicit_text(r)?.clone()))
            .collect::<TestResult<Vec<_>>>()?;
        let saved = capture(&registry)?;
        let other = group_from_paths("other", &[paths[0].clone(), paths[0].clone()]);
        let empty = group_from_paths("empty", &[]);
        let mut groups = TextTabGroups::new(vec![
            group_from_paths("g", &[paths[1].clone(), paths[3].clone()]),
            other.clone(),
            empty.clone(),
        ]);
        groups.close_group("g", &mut registry);
        assert_layout(&registry, &saved, &[0, 2], Some(1))?;
        assert_queue(
            &registry,
            &[(paths[1].clone(), false), (paths[3].clone(), true)],
        );
        assert_eq!(groups.groups(), &[other, empty]);
        roundtrip(&hosts[0])?;
        roundtrip(&hosts[1])?;
        readonly(&hosts[2])?;
        readonly(&hosts[3])
    })
}

fn prepare(registry: &mut TextDocumentRegistry, root: &Path) -> TestResult {
    for slot in [2, 3] {
        let host = FunctionalEditorHost::with_file(&root.join(["c", "d"][slot - 2]), true)?;
        registry.records[slot].set_content(RecordContent::Text(host));
    }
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
    }
    for (slot, record) in registry.records.iter().enumerate() {
        *explicit_text(record)?.effect_error_slot().borrow_mut() = Some(format!("effect-{slot}"));
    }
    registry.records[3].is_pinned = true;
    registry.active = Some(1);
    Ok(())
}

fn roundtrip(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert_eq!(before.text, "first");
    assert_eq!(before.selection, ByteSelection::new(5, 2));
    assert!(before.dirty);
    history(host, true)?;
    let redone = host.state();
    assert_eq!(redone.text, "second");
    assert_eq!(redone.selection, ByteSelection::new(4, 1));
    assert_eq!(redone.revision, before.revision + 1);
    assert_eq!((redone.undo_len, redone.redo_len), (2, 0));
    assert!(redone.dirty);
    history(host, false)?;
    let undone = host.state();
    assert_eq!(undone.text, "first");
    assert_eq!(undone.selection, ByteSelection::new(5, 2));
    assert_eq!(undone.revision, before.revision + 2);
    assert_eq!((undone.undo_len, undone.redo_len), (1, 1));
    assert!(undone.dirty);
    Ok(())
}
