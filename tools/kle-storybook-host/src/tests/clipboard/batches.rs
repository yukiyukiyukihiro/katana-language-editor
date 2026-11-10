use super::{
    ClipboardOperation, FunctionalEditorHost, HostError, apply_batch, clipboard_event,
    move_selection, selected_host,
};
use std::{error::Error, fs};

#[test]
fn system_copy_then_unknown_command_rejects_batch_before_backend_init() -> Result<(), HostError> {
    let host = selected_host("text", false, 0, 4)?.with_system_clipboard();
    let before = host.state();
    let result = apply_batch(
        &host,
        vec![clipboard_event(ClipboardOperation::Copy, 0, 4)],
        vec!["unknown-command"],
    );
    assert!(matches!(result, Err(HostError::UnsupportedEvent)));
    assert_eq!(host.state(), before);
    assert!(!host.shared().borrow().clipboard.has_pending_write());
    Ok(())
}

#[test]
fn system_copy_and_save_reject_without_changing_file_or_host() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    fs::write(&path, "text")?;
    let host = FunctionalEditorHost::with_file(&path, false)?.with_system_clipboard();
    move_selection(&host, 0, 4)?;
    apply_batch(&host, Vec::new(), vec!["bold"])?;
    move_selection(&host, 0, 8)?;
    let before = host.state();
    assert!(matches!(
        apply_batch(
            &host,
            vec![clipboard_event(ClipboardOperation::Copy, 0, 8)],
            vec!["save"]
        ),
        Err(HostError::MixedExternalWrites)
    ));
    assert_eq!(fs::read_to_string(path)?, "text");
    assert_eq!(host.state(), before);
    let state = host.shared();
    let state = state.borrow();
    assert!(!state.clipboard.has_pending_write());
    assert!(!state.storage.has_pending_save());
    Ok(())
}
