use std::path::PathBuf;

use katana_core::document::Document;

#[test]
fn dirty_tracks_buffer_mutations_until_mark_clean() {
    let original = "元の本文";
    let edited = "編集済み";
    let mut document = Document::new(PathBuf::from("dirty.md"), original);
    assert!(!document.is_dirty);

    document.update_buffer(edited);
    assert!(document.is_dirty);
    document.update_buffer(original);
    assert_eq!(document.buffer, original);
    assert!(document.is_dirty);

    document.mark_clean();
    assert!(!document.is_dirty);
    assert_eq!(document.saved_revision, 2);
    document.update_buffer(edited);
    assert!(document.is_dirty);
    document.update_buffer(original);
    assert_eq!(document.buffer, original);
    assert!(document.is_dirty);
    assert_eq!(document.revision, 4);
    assert_eq!(document.saved_revision, 2);
}

#[test]
fn unchanged_buffer_preserves_clean_state_and_mark_clean_clears_dirty() {
    let original = "本文";
    let mut document = Document::new(PathBuf::from("dirty.md"), original);
    document.update_buffer(original);
    assert!(!document.is_dirty);
    assert_eq!(document.revision, 0);
    assert_eq!(document.saved_revision, 0);

    document.update_buffer("変更");
    assert!(document.is_dirty);
    document.mark_clean();
    assert!(!document.is_dirty);
    assert_eq!(document.saved_revision, document.revision);
}
