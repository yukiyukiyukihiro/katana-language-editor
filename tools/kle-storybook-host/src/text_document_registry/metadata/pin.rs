use super::support::{assert_layout, assert_queue, close_file, four_documents};
use super::{Checkpoint, TestResult, TextDocumentRegistry, active, edit, history, with_fs};
use crate::text_document_registry::tests::explicit_text;
use crate::{FunctionalEditorHost, HostError};
use katana_language_editor::editing::{ByteSelection, EditingError};

const WRITABLE_DOCUMENT_COUNT: usize = 3;
const EDITED_SELECTION_END: usize = 5;
const LATER_SELECTION_END: usize = 4;

struct ToggleStep {
    index: usize,
    pinned: bool,
    order: &'static [(usize, bool)],
}

const STEPS: &[ToggleStep] = &[
    ToggleStep {
        index: 2,
        pinned: true,
        order: &[(2, true), (0, false), (1, false), (3, false)],
    },
    ToggleStep {
        index: 3,
        pinned: true,
        order: &[(2, true), (3, true), (0, false), (1, false)],
    },
    ToggleStep {
        index: 2,
        pinned: true,
        order: &[(2, true), (3, true), (0, true), (1, false)],
    },
    ToggleStep {
        index: 1,
        pinned: false,
        order: &[(2, true), (0, true), (3, false), (1, false)],
    },
    ToggleStep {
        index: 0,
        pinned: false,
        order: &[(0, true), (2, false), (3, false), (1, false)],
    },
    ToggleStep {
        index: 0,
        pinned: false,
        order: &[(0, false), (2, false), (3, false), (1, false)],
    },
    ToggleStep {
        index: 3,
        pinned: true,
        order: &[(1, true), (0, false), (2, false), (3, false)],
    },
    ToggleStep {
        index: 0,
        pinned: false,
        order: &[(1, false), (0, false), (2, false), (3, false)],
    },
];

const INITIAL: &[(usize, bool)] = &[(0, false), (1, false), (2, false), (3, false)];
const APPENDED: &[(usize, bool)] = &[(2, true), (0, false), (1, false), (3, false), (4, false)];

#[test]
fn new_and_default_metadata_are_empty_and_invalid_indices_are_rejected() {
    for mut registry in [TextDocumentRegistry::new(), TextDocumentRegistry::default()] {
        for index in [0, usize::MAX] {
            assert_eq!(registry.is_pinned(index), None);
            assert_eq!(registry.toggle_pin(index), None);
            assert_eq!(registry.force_close(index), None);
        }
        assert_eq!(registry.recently_closed().count(), 0);
        assert_eq!(registry.pop_recently_closed(), None);
        registry.clear_recently_closed();
        assert_eq!(registry.recently_closed().count(), 0);
        assert_eq!(registry.active_path(), None);
    }
}

#[test]
fn repeated_pin_and_unpin_follow_literal_stable_order_and_preserve_active_host() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = four_documents(root)?;
        assert_layout(&registry, &paths, INITIAL, 3);
        let readonly = explicit_text(&registry.records[3])?.clone();
        close_file(&mut registry, root, "closed.md", true)?;
        assert_queue(&registry, root, &[("closed.md", true)]);
        prepare_history(&mut registry, &paths)?;
        let before = Checkpoint::capture(&registry)?;
        for step in STEPS {
            assert_eq!(registry.toggle_pin(step.index), Some(step.pinned));
            assert_layout(&registry, &paths, step.order, 1);
            before.assert_retained_content(&registry)?;
            before.assert_queue_unchanged(&registry);
        }
        assert_history_operates(active(&registry)?)?;
        assert_readonly_rejects_edit(&readonly)
    })
}

pub(super) fn prepare_history(
    registry: &mut TextDocumentRegistry,
    paths: &[std::path::PathBuf],
) -> TestResult {
    for path in paths.iter().take(WRITABLE_DOCUMENT_COUNT) {
        registry.activate_text(path, false)?;
        edit(
            active(registry)?,
            "edited",
            ByteSelection::new(2, EDITED_SELECTION_END),
        )?;
        edit(
            active(registry)?,
            "later",
            ByteSelection::new(1, LATER_SELECTION_END),
        )?;
        history(active(registry)?, false)?;
        let state = active(registry)?.state();
        assert!(state.dirty);
        assert_eq!((state.undo_len, state.redo_len), (1, 1));
    }
    registry.activate_text(&paths[1], false)?;
    Ok(())
}

pub(super) fn assert_history_operates(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    history(host, true)?;
    let redone = host.state();
    assert_eq!(redone.text, "later");
    assert_eq!(redone.selection, ByteSelection::new(1, LATER_SELECTION_END));
    assert_eq!(redone.revision, before.revision + 1);
    assert_eq!((redone.undo_len, redone.redo_len), (2, 0));
    history(host, false)?;
    let undone = host.state();
    assert_eq!(undone.text, "edited");
    assert_eq!(
        undone.selection,
        ByteSelection::new(2, EDITED_SELECTION_END)
    );
    assert_eq!(undone.revision, before.revision + 2);
    assert_eq!((undone.undo_len, undone.redo_len), (1, 1));
    assert!(undone.dirty);
    Ok(())
}

fn assert_readonly_rejects_edit(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert!(before.read_only);
    assert!(matches!(
        edit(host, "blocked", ByteSelection::new(0, 0)),
        Err(HostError::Editing(EditingError::ReadOnly))
    ));
    assert_eq!(host.state(), before);
    Ok(())
}

#[test]
fn a_new_load_appends_unpinned_without_replacing_retained_hosts() -> TestResult {
    with_fs(|root| {
        let (mut registry, mut paths) = four_documents(root)?;
        registry.activate_text(&paths[1], false)?;
        assert_eq!(registry.toggle_pin(2), Some(true));
        let before = Checkpoint::capture(&registry)?;
        let path = super::write(root, "E.md", b"new")?;
        assert_eq!(
            registry.activate_text(&path, true)?,
            super::Activation::Opened
        );
        paths.push(path);
        assert_layout(&registry, &paths, APPENDED, 4);
        assert!(active(&registry)?.state().read_only);
        before.assert_retained_content(&registry)?;
        assert_eq!(registry.recently_closed().count(), 0);
        Ok(())
    })
}
