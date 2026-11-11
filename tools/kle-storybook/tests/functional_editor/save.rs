use std::{
    fs,
    path::{Path, PathBuf},
};

use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass as Class, KucInteractionLocatorError, KucInteractionSelector,
};
use kle_storybook_host::FunctionalEditorHost;
use tempfile::TempDir;

use super::{
    context_route::open_root,
    document::assert_document,
    selection::{focus_text, select_all},
    support::{Session, input},
};

const ORIGINAL: &str = "日本語⭐️";
const BOLD: &str = "**日本語⭐️**";

#[test]
fn actual_kuc_save_persists_file_and_rebases_dirty_for_undo_redo() -> Result<(), String> {
    let (_directory, path, mut session) = file_session(false)?;
    assert_document(&session, ORIGINAL, (15, 15), 1, (0, 0), false)?;
    bold_selection(&mut session)?;
    assert_file(&path, ORIGINAL)?;
    save_from_context(&mut session)?;
    assert_file(&path, BOLD)?;
    undo_redo_saved_document(&mut session, &path)
}

#[test]
fn actual_kuc_memory_document_save_locator_is_disabled() -> Result<(), String> {
    let mut session = Session::new(ORIGINAL, false)?;
    assert_save_disabled(&mut session)
}

#[test]
fn actual_kuc_readonly_clean_file_save_is_enabled_and_has_no_effect() -> Result<(), String> {
    let (_directory, path, mut session) = file_session(true)?;
    focus_text(&mut session)?;
    let before = session.state();
    open_root(&mut session)?;
    session.click("save", Class::ContextMenuItem)?;
    if session.state() != before {
        return Err(format!(
            "clean read-only Save changed document state: {:?}",
            session.state()
        ));
    }
    assert_file(&path, ORIGINAL)?;
    session.assert_accesskit_text(ORIGINAL)
}

fn bold_selection(session: &mut Session) -> Result<(), String> {
    select_all(session)?;
    session.click("bold", Class::FloatingToolbar)?;
    assert_document(session, BOLD, (2, 17), 2, (1, 0), true)?;
    session.assert_accesskit_text(BOLD)
}

fn save_from_context(session: &mut Session) -> Result<(), String> {
    select_all(session)?;
    assert_document(session, BOLD, (0, 19), 2, (1, 0), true)?;
    let before = session.state();
    open_root(session)?;
    if session.state() != before {
        return Err(format!(
            "opening Save context changed document state: {:?}",
            session.state()
        ));
    }
    session.click("save", Class::ContextMenuItem)?;
    assert_document(session, BOLD, (0, 19), 2, (1, 0), false)?;
    session.assert_accesskit_text(BOLD)
}

fn undo_redo_saved_document(session: &mut Session, path: &Path) -> Result<(), String> {
    session.click("undo", Class::Toolbar)?;
    assert_document(session, ORIGINAL, (0, 15), 3, (0, 1), true)?;
    assert_file(path, BOLD)?;
    session.assert_accesskit_text(ORIGINAL)?;
    session.click("redo", Class::Toolbar)?;
    assert_document(session, BOLD, (2, 17), 4, (1, 0), true)?;
    assert_file(path, BOLD)?;
    session.assert_accesskit_text(BOLD)?;
    save_again_after_redo(session, path)
}

fn save_again_after_redo(session: &mut Session, path: &Path) -> Result<(), String> {
    select_all(session)?;
    assert_document(session, BOLD, (0, 19), 4, (1, 0), true)?;
    open_root(session)?;
    session.click("save", Class::ContextMenuItem)?;
    assert_document(session, BOLD, (0, 19), 4, (1, 0), false)?;
    assert_file(path, BOLD)?;
    session.assert_accesskit_text(BOLD)
}

fn assert_save_disabled(session: &mut Session) -> Result<(), String> {
    select_all(session)?;
    let before = session.state();
    open_root(session)?;
    let mut observed = None;
    session.frame(input(Vec::new()), |locator| {
        observed =
            Some(locator.begin_click(KucInteractionSelector::new("save", Class::ContextMenuItem)));
    })?;
    if !matches!(observed, Some(Err(KucInteractionLocatorError::Disabled))) {
        return Err(
            "KUC Save locator was not disabled for the unavailable storage capability".into(),
        );
    }
    if session.state() != before {
        return Err(format!(
            "disabled Save context changed document state: {:?}",
            session.state()
        ));
    }
    session.assert_accesskit_text(&before.text)
}

fn file_session(read_only: bool) -> Result<(TempDir, PathBuf, Session), String> {
    let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
    let path = directory.path().join("document.md");
    fs::write(&path, ORIGINAL).map_err(|error| error.to_string())?;
    let host =
        FunctionalEditorHost::with_file(&path, read_only).map_err(|error| error.to_string())?;
    let session = Session::with_host(host)?;
    Ok((directory, path, session))
}

fn assert_file(path: &Path, expected: &str) -> Result<(), String> {
    let actual = fs::read(path).map_err(|error| error.to_string())?;
    if actual.as_slice() != expected.as_bytes() {
        return Err(format!(
            "persisted file differed at {path:?}: expected={expected:?}, actual bytes={actual:?}"
        ));
    }
    Ok(())
}
