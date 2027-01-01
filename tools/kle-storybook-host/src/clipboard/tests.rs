use super::{ClipboardError, ClipboardState};
use std::rc::Rc;

#[test]
fn disabled_clipboard_rejects_reads_and_writes() {
    let mut state = ClipboardState::disabled();

    assert!(matches!(
        state.read_text(),
        Err(ClipboardError::Unconfigured)
    ));
    assert!(matches!(
        state.prepare_write("text".to_owned()),
        Err(ClipboardError::Unconfigured)
    ));
    assert!(!state.has_pending_write());
}

#[test]
fn prepare_write_does_not_create_the_backend() {
    let mut state = ClipboardState::system();

    assert!(state.prepare_write("text".to_owned()).is_ok());
    assert!(state.backend.borrow().is_none());
}

#[test]
fn pending_value_is_read_without_creating_the_backend() {
    let mut state = ClipboardState::system();
    assert!(state.prepare_write("日本語⭐️".to_owned()).is_ok());

    assert!(matches!(
        state.read_text(),
        Ok(text) if text == "日本語⭐️"
    ));
    assert!(state.backend.borrow().is_none());
}

#[test]
fn flush_without_pending_write_is_a_noop() {
    let mut state = ClipboardState::system();

    assert!(state.flush_write().is_ok());
    assert!(state.backend.borrow().is_none());
    assert!(!state.has_pending_write());
}

#[test]
fn clones_have_independent_pending_values_and_share_backend_slot() {
    let mut original = ClipboardState::system();
    let cloned = original.clone();
    assert!(original.prepare_write("original".to_owned()).is_ok());

    assert!(matches!(original.read_text(), Ok(text) if text == "original"));
    assert!(Rc::ptr_eq(&original.backend, &cloned.backend));
    assert!(original.has_pending_write());
    assert!(!cloned.has_pending_write());
    assert!(cloned.pending_write.is_none());
}
