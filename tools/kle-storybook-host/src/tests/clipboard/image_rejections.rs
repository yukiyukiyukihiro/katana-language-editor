use super::image_ingest::{candidate, file_host, payload};
use super::{
    ClipboardOperation, Event, FunctionalEditorHost, HostEffectApplier, HostError, apply_text,
    clipboard_event,
};
use crate::image_asset_io::ImageAssetError;
use katana_language_editor::editing::EditingError;
use std::{error::Error, fs};

const TEXT_END: usize = 4;

#[test]
fn later_invalid_event_prevents_publication() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let before = host.state();
    let mut next = candidate(&host)?;
    let invalid = Event::SelectionChanged {
        selection_start: usize::MAX,
        selection_end: 0,
    };
    assert!(matches!(
        HostEffectApplier::apply_texts(&mut next, vec![invalid]),
        Err(HostError::Editing(EditingError::InvalidByteOffset { .. }))
    ));
    assert_eq!(host.state(), before);
    assert!(!directory.path().join("images").exists());
    Ok(())
}

#[test]
fn undo_and_redo_in_same_batch_reject_as_conflict() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    for redo in [false, true] {
        let mut next = candidate(&host)?;
        next.undo()?;
        if redo {
            next.redo()?;
        }
        assert!(matches!(
            next.validate_image_batch(&host.shared().borrow()),
            Err(HostError::ImageAsset(ImageAssetError::ConflictingBatch))
        ));
    }
    assert!(!directory.path().join("images").exists());
    Ok(())
}

#[test]
fn earlier_edit_and_second_image_are_typed_conflicts() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let mut next = host.shared().borrow().clone();
    next.apply_operation(katana_language_editor::markdown::MarkdownOperation::Bold)?;
    next.apply_captured_paste(payload())?;
    assert!(matches!(
        next.validate_image_batch(&host.shared().borrow()),
        Err(HostError::ImageAsset(ImageAssetError::ConflictingBatch))
    ));
    let mut next = candidate(&host)?;
    assert!(matches!(
        next.apply_captured_paste(payload()),
        Err(HostError::ImageAsset(ImageAssetError::ConflictingBatch))
    ));
    assert!(!directory.path().join("images").exists());
    Ok(())
}

#[test]
fn save_and_pending_clipboard_write_reject_before_io() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?.with_system_clipboard();
    let mut next = candidate(&host)?;
    next.prepare_save()?;
    assert!(matches!(
        next.flush_external_io(),
        Err(HostError::MixedExternalWrites)
    ));
    let mut next = candidate(&host)?;
    next.clipboard.prepare_write("text".into())?;
    assert!(matches!(
        next.flush_external_io(),
        Err(HostError::MixedExternalWrites)
    ));
    assert!(host.shared().borrow().clipboard.backend_is_uninitialized());
    assert!(!directory.path().join("images").exists());
    Ok(())
}

#[test]
fn empty_copy_remains_noop_next_to_image() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?.with_system_clipboard();
    let mut next = candidate(&host)?;
    next.apply_clipboard(ClipboardOperation::Copy, next.snapshot.selection())?;
    assert!(!next.clipboard.has_pending_write());
    next.validate_image_batch(&host.shared().borrow())?;
    next.flush_external_io()?;
    assert_eq!(
        fs::read(directory.path().join("images/fixed.png"))?,
        b"asset bytes"
    );
    assert_eq!(
        fs::read_to_string(directory.path().join("document.txt"))?,
        "text"
    );
    Ok(())
}

fn paste_batch() -> crate::event_batch::EventBatch {
    crate::event_batch::EventBatch {
        text: vec![clipboard_event(
            ClipboardOperation::Paste,
            TEXT_END,
            TEXT_END,
        )],
        toolbar: Vec::new(),
        search: Vec::new(),
    }
}

#[test]
fn stale_revision_and_projection_reject_before_clipboard() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?.with_system_clipboard();
    assert!(matches!(
        HostEffectApplier::apply_batch(&host.shared(), 0, 0, paste_batch()),
        Err(HostError::StaleRevision { .. })
    ));
    assert!(matches!(
        HostEffectApplier::apply_batch(&host.shared(), 1, 1, paste_batch()),
        Err(HostError::StaleProjection)
    ));
    assert!(host.shared().borrow().clipboard.backend_is_uninitialized());
    assert!(!directory.path().join("images").exists());
    Ok(())
}

#[test]
fn readonly_paste_rejects_before_clipboard() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    file_host(directory.path())?;
    let readonly = FunctionalEditorHost::with_file(&directory.path().join("document.txt"), true)?
        .with_system_clipboard();
    assert!(matches!(
        apply_text(&readonly, paste_batch().text),
        Err(HostError::Editing(EditingError::ReadOnly))
    ));
    assert!(
        readonly
            .shared()
            .borrow()
            .clipboard
            .backend_is_uninitialized()
    );
    assert!(!directory.path().join("images").exists());
    Ok(())
}
