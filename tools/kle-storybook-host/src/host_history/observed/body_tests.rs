use super::*;
use katana_ui_core::{atom::TextAreaEvent, text_surface::TextSurfaceEvent};

const ORIGINAL: &str = "original body 日本語⭐️";
const CHANGED: &str = "changed body 日本語⭐️";
const LATER_REVISION: u64 = 10;

#[test]
fn presented_body_and_candidate_clone_share_the_actual_snapshot_buffer() -> Result<(), EditingError>
{
    let selection = ByteSelection::new(ORIGINAL.len(), ORIGINAL.len());
    let document = DocumentSnapshot::new(ORIGINAL, selection, 1, false)?;
    let body = Body::from_snapshot(&document);
    let cloned = body.clone();
    assert!(std::ptr::eq(body.text().as_ptr(), document.text().as_ptr()));
    assert!(std::ptr::eq(
        cloned.text().as_ptr(),
        document.text().as_ptr()
    ));
    Ok(())
}

#[test]
fn raw_body_and_candidate_clone_share_the_received_input_buffer()
-> Result<(), Box<dyn std::error::Error>> {
    let document = DocumentSnapshot::new(ORIGINAL, ByteSelection::new(0, 0), 1, false)?;
    let raw = crate::HistoryInputDocument::presented(document).observe(&[
        TextSurfaceEvent::TextArea(TextAreaEvent::Change(CHANGED.into())),
        TextSurfaceEvent::SelectionChanged {
            selection_start: CHANGED.len(),
            selection_end: CHANGED.len(),
        },
    ])?;
    let body = Body::from_input(&raw);
    assert!(std::ptr::eq(body.text().as_ptr(), raw.text().as_ptr()));
    assert!(std::ptr::eq(
        body.clone().text().as_ptr(),
        raw.text().as_ptr()
    ));
    Ok(())
}

#[test]
fn body_equality_ignores_source_revision_metadata() -> Result<(), EditingError> {
    let selection = ByteSelection::new(0, ORIGINAL.len());
    let first = DocumentSnapshot::new(ORIGINAL, selection, 1, false)?;
    let later = DocumentSnapshot::new(ORIGINAL, selection, LATER_REVISION, false)?;
    assert_eq!(Body::from_snapshot(&first), Body::from_snapshot(&later));
    Ok(())
}
