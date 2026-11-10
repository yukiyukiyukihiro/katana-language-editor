use crate::FunctionalEditorHost;
use crate::text_document_registry::registered_test_hosts::RegisteredHosts;
use crate::text_document_registry::tests::{TestResult, edit, history};
use crate::text_document_registry::{RecordContent, TextDocumentRegistry};
use katana_language_editor::editing::ByteSelection;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(super) const FIRST_SLOT: usize = 0;
const SECOND_SLOT: usize = 1;
const READONLY_SLOT: usize = 2;
pub(super) const INVALID_SLOT: usize = 3;
const MISSING_SLOT: usize = 4;
pub(super) const INVALID_RAW_ACTIVE: usize = usize::MAX;
const FIRST_SELECTION: usize = 3;
const SECOND_SELECTION: usize = 5;
const HISTORY_STEP: usize = 1;
const INVALID_UTF8: &[u8] = &[0xff];
const UNRELATED_BYTES: &[u8] = &[0x00, 0x01, 0xff];
pub(super) const PENDING_TEXT: &str = "pending: exact clipboard value";
const FIRST_EDIT: &str = "first-edited";
const SECOND_EDIT: &str = "second-edited";

pub(super) struct Fixture {
    pub(super) registry: TextDocumentRegistry,
    paths: Vec<PathBuf>,
}

impl Fixture {
    pub(super) fn new(root: &Path) -> TestResult<Self> {
        let paths = create_files(root)?;
        let mut registry = TextDocumentRegistry::new_with_system_clipboard();
        registry.activate_text(&paths[FIRST_SLOT], false)?;
        registry.activate_text(&paths[SECOND_SLOT], false)?;
        registry.activate_text(&paths[READONLY_SLOT], true)?;
        seed_loaded(&registry)?;
        registry.append_unloaded(&paths[INVALID_SLOT]);
        registry.append_unloaded(&paths[MISSING_SLOT]);
        seed_layout(&mut registry, root);
        Ok(Self { registry, paths })
    }

    pub(super) fn failed_paths(&self) -> Vec<(usize, PathBuf)> {
        [INVALID_SLOT, MISSING_SLOT]
            .into_iter()
            .map(|slot| (slot, self.paths[slot].clone()))
            .collect()
    }

    pub(super) fn loaded_targets(&self) -> Vec<(usize, PathBuf, bool)> {
        vec![
            (FIRST_SLOT, self.paths[FIRST_SLOT].clone(), true),
            (READONLY_SLOT, self.paths[READONLY_SLOT].clone(), false),
        ]
    }

    pub(super) fn is_unloaded(&self, slot: usize) -> bool {
        matches!(self.registry.records[slot].content, RecordContent::Unloaded)
    }
}

fn create_files(root: &Path) -> TestResult<Vec<PathBuf>> {
    let paths = vec![
        root.join("first.md"),
        root.join("second.md"),
        root.join("readonly.md"),
        root.join(".").join("invalid.md"),
        root.join(".").join("missing.md"),
    ];
    fs::write(&paths[FIRST_SLOT], "first disk")?;
    fs::write(&paths[SECOND_SLOT], "second disk")?;
    fs::write(&paths[READONLY_SLOT], "readonly disk")?;
    fs::write(&paths[INVALID_SLOT], INVALID_UTF8)?;
    let assets = root.join("assets");
    fs::create_dir(&assets)?;
    fs::write(assets.join("unrelated.bin"), UNRELATED_BYTES)?;
    fs::create_dir(assets.join("empty"))?;
    Ok(paths)
}

fn seed_loaded(registry: &TextDocumentRegistry) -> TestResult {
    for (slot, host) in RegisteredHosts::capture(registry)?.iter().enumerate() {
        if !host.state().read_only {
            seed_history(host)?;
        }
        host.shared()
            .borrow_mut()
            .clipboard
            .prepare_write(PENDING_TEXT.to_owned())?;
        assert!(host.shared().borrow().clipboard.backend_is_uninitialized());
        *host.effect_error_slot().borrow_mut() = Some(format!("fixture-notice-{slot}"));
        assert!(host.last_effect_error().is_some());
    }
    Ok(())
}

fn seed_history(host: &FunctionalEditorHost) -> TestResult {
    edit(
        host,
        FIRST_EDIT,
        ByteSelection::new(FIRST_SELECTION, FIRST_SELECTION),
    )?;
    edit(
        host,
        SECOND_EDIT,
        ByteSelection::new(SECOND_SELECTION, SECOND_SELECTION),
    )?;
    history(host, false)?;
    let state = host.state();
    assert!(state.dirty);
    assert_eq!(
        (state.undo_len, state.redo_len),
        (HISTORY_STEP, HISTORY_STEP)
    );
    assert_eq!(state.text, FIRST_EDIT);
    Ok(())
}

fn seed_layout(registry: &mut TextDocumentRegistry, root: &Path) {
    for (slot, record) in registry.records.iter_mut().enumerate() {
        record.is_pinned = matches!(slot, FIRST_SLOT | READONLY_SLOT | INVALID_SLOT);
    }
    let raw = root.join(".").join("recent.md");
    registry.recently_closed = [(raw.clone(), true), (raw, false)].into();
    registry.active = Some(FIRST_SLOT);
}
