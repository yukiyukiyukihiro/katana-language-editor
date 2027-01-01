use super::{ByteSelection, FunctionalEditorHost, HostError, Path, PathBuf, TestResult};
use super::{TextDocumentRegistry, TextTabGroup, edit, explicit_text, fs, history};

const FIXTURE_DOCUMENT_COUNT: usize = 5;
const WRITABLE_DOCUMENT_SLOT: usize = 0;
const FIRST_UNLOADED_DOCUMENT_SLOT: usize = 1;
const MISSING_DOCUMENT_SLOT: usize = 2;
const INVALID_DOCUMENT_SLOT: usize = 3;
const READONLY_DOCUMENT_SLOT: usize = 4;
const UNLOADED_DOCUMENT_RANGE_END: usize = 4;
const INVALID_UTF8_DOCUMENT_BYTES: [u8; 2] = [0xff, 0xfe];
const FIRST_EDIT_SELECTION: ByteSelection = ByteSelection::new(5, 2);
const SECOND_EDIT_SELECTION: ByteSelection = ByteSelection::new(4, 1);
const PENDING_SAVE_REVISION: u64 = 77;
const SEARCH_RESULT_RANGE_END: usize = 5;

pub(super) struct Fixture {
    pub registry: TextDocumentRegistry,
    pub paths: [PathBuf; FIXTURE_DOCUMENT_COUNT],
    pub writable: FunctionalEditorHost,
    pub readonly: FunctionalEditorHost,
}

impl Fixture {
    pub(super) fn new(root: &Path, active: Option<usize>) -> TestResult<Self> {
        let paths = ["a.md", "b.md", "missing.md", "invalid.md", "e.md"].map(|p| root.join(p));
        for slot in [
            WRITABLE_DOCUMENT_SLOT,
            FIRST_UNLOADED_DOCUMENT_SLOT,
            READONLY_DOCUMENT_SLOT,
        ] {
            fs::write(&paths[slot], b"disk")?;
        }
        fs::write(&paths[INVALID_DOCUMENT_SLOT], INVALID_UTF8_DOCUMENT_BYTES)?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&paths[WRITABLE_DOCUMENT_SLOT], false)?;
        let writable = explicit_text(&registry.records[0])?.clone();
        seed(&writable)?;
        for path in &paths[FIRST_UNLOADED_DOCUMENT_SLOT..UNLOADED_DOCUMENT_RANGE_END] {
            registry.append_unloaded(path);
        }
        registry.activate_text(&paths[READONLY_DOCUMENT_SLOT], true)?;
        let readonly = explicit_text(&registry.records[READONLY_DOCUMENT_SLOT])?.clone();
        *readonly.effect_error_slot().borrow_mut() = Some("readonly-effect".into());
        registry.recently_closed = [(root.join("old"), true), (root.join("old"), false)].into();
        registry.active = active;
        Ok(Self {
            registry,
            paths,
            writable,
            readonly,
        })
    }

    pub(super) fn assert_disk(&self) -> TestResult {
        for slot in [
            WRITABLE_DOCUMENT_SLOT,
            FIRST_UNLOADED_DOCUMENT_SLOT,
            READONLY_DOCUMENT_SLOT,
        ] {
            assert_eq!(fs::read(&self.paths[slot])?, b"disk");
        }
        assert!(!self.paths[MISSING_DOCUMENT_SLOT].exists());
        assert_eq!(
            fs::read(&self.paths[INVALID_DOCUMENT_SLOT])?,
            INVALID_UTF8_DOCUMENT_BYTES
        );
        Ok(())
    }

    pub(super) fn assert_external(&self) -> TestResult {
        roundtrip(&self.writable)?;
        let before = self.readonly.state();
        let error = edit(&self.readonly, "blocked", ByteSelection::new(0, 0))
            .err()
            .ok_or("readonly edit succeeded")?;
        assert!(matches!(
            error,
            HostError::Editing(katana_language_editor::editing::EditingError::ReadOnly)
        ));
        assert_eq!(self.readonly.state(), before);
        Ok(())
    }
}

fn seed(host: &FunctionalEditorHost) -> TestResult {
    edit(host, "first", FIRST_EDIT_SELECTION)?;
    edit(host, "second", SECOND_EDIT_SELECTION)?;
    history(host, false)?;
    let shared = host.shared();
    let mut state = shared.borrow_mut();
    state.storage.prepare_save("pending body")?;
    state.pending_save_revision = Some(PENDING_SAVE_REVISION);
    state.search.as_mut().ok_or("search missing")?.query = "first".into();
    state.search_visible = true;
    state.refresh_search()?;
    state
        .search_navigation
        .activate(&(0..SEARCH_RESULT_RANGE_END))?;
    drop(state);
    assert_eq!(host.allocate_projection_revision()?, 1);
    *host.effect_error_slot().borrow_mut() = Some("retained-effect".into());
    Ok(())
}

pub(super) fn roundtrip(host: &FunctionalEditorHost) -> TestResult {
    let before = host.state();
    assert_eq!(before.text, "first");
    assert_eq!(before.selection, FIRST_EDIT_SELECTION);
    assert_eq!((before.undo_len, before.redo_len), (1, 1));
    history(host, true)?;
    assert_eq!(host.state().text, "second");
    assert_eq!(host.state().selection, SECOND_EDIT_SELECTION);
    assert_eq!((host.state().undo_len, host.state().redo_len), (2, 0));
    history(host, false)?;
    assert_eq!(host.state().text, before.text);
    assert_eq!(host.state().selection, before.selection);
    assert_eq!((host.state().undo_len, host.state().redo_len), (1, 1));
    assert_eq!(host.state().revision, before.revision + 2);
    assert!(host.state().dirty);
    Ok(())
}

pub(super) fn group(id: &str, paths: &[PathBuf]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: "Mixed".into(),
        color_hex: "#123456".into(),
        collapsed: false,
        members: paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect(),
    }
}
