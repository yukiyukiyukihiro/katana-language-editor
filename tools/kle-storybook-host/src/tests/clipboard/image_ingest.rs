use super::{
    Event, FunctionalEditorHost, HostError, TextSurfaceHistoryOperation, apply_text, move_selection,
};
use crate::{
    ImageAssetSettings,
    host::State,
    image_clipboard::{CapturedPaste, ClipboardImagePayload},
};
use std::{error::Error, fs, sync::Arc};

const SELECTION_ANCHOR: usize = 3;
const SELECTION_FOCUS: usize = 1;

// 取得済みpayloadのhost/FS契約であり、OS clipboardやKUC実入力のE2Eではない。
pub(super) fn payload() -> CapturedPaste {
    CapturedPaste::Image(ClipboardImagePayload {
        bytes: Arc::from(&b"asset bytes"[..]),
        extension: "png",
    })
}

pub(super) fn file_host(
    directory: &std::path::Path,
) -> Result<FunctionalEditorHost, Box<dyn Error>> {
    let path = directory.join("document.txt");
    fs::write(&path, "text")?;
    Ok(
        FunctionalEditorHost::with_file(&path, false)?.with_image_asset_settings(
            ImageAssetSettings {
                image_save_directory: "images".into(),
                image_name_format: "fixed".into(),
                create_directory_if_not_exists: true,
            },
        ),
    )
}

pub(super) fn candidate(host: &FunctionalEditorHost) -> Result<State, HostError> {
    let mut next = host.shared().borrow().clone();
    next.apply_captured_paste(payload())?;
    Ok(next)
}

#[test]
fn captured_image_uses_selection_history_and_separate_undo_redo_without_asset_io()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    move_selection(&host, SELECTION_ANCHOR, SELECTION_FOCUS)?;
    let mut next = candidate(&host)?;
    assert!(!directory.path().join("images").exists());
    next.validate_image_batch(&host.shared().borrow())?;
    next.flush_external_io()?;
    *host.shared().borrow_mut() = next;
    let inserted = host.state();
    assert_eq!(inserted.text, "t![](images/fixed.png)t");
    assert_eq!(inserted.selection.anchor(), inserted.text.len() - 1);
    assert_eq!(inserted.selection.focus(), inserted.text.len() - 1);
    assert!(inserted.dirty);
    assert_eq!(inserted.undo_len, 1);
    verify_undo_redo(&host, directory.path(), &inserted.text)?;
    Ok(())
}

fn verify_undo_redo(
    host: &FunctionalEditorHost,
    directory: &std::path::Path,
    inserted: &str,
) -> Result<(), Box<dyn Error>> {
    let asset = directory.join("images/fixed.png");
    assert_eq!(fs::read(&asset)?, b"asset bytes");
    fs::write(&asset, b"external sentinel")?;
    for operation in [
        TextSurfaceHistoryOperation::Undo,
        TextSurfaceHistoryOperation::Redo,
    ] {
        apply_text(host, vec![Event::HistoryRequested(operation)])?;
        assert_eq!(fs::read(&asset)?, b"external sentinel");
    }
    assert_eq!(host.state().text, inserted);
    Ok(())
}
#[test]
fn cloning_prepared_state_retains_pending_without_writing_and_projection_does_no_io()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let next = candidate(&host)?;
    let cloned = next.clone();
    assert!(next.image_ingest.has_pending());
    assert!(cloned.image_ingest.has_pending());
    assert_eq!(next.snapshot, cloned.snapshot);
    cloned.validate_image_batch(&host.shared().borrow())?;
    crate::projection::LeaseFactory::new(&host).issue(0)?;
    assert!(!directory.path().join("images").exists());
    assert!(!host.shared().borrow().image_ingest.has_pending());
    Ok(())
}
