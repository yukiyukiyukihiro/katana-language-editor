use super::{ByteSelection, DocumentSnapshot, EditTransaction, EditingError};
use std::sync::Arc;

#[test]
fn applying_edit_keeps_previous_snapshot_unchanged_and_shares_result_text()
-> Result<(), EditingError> {
    const BEFORE_END: usize = "before".len();
    const AFTER_END: usize = "after".len();
    let selection = ByteSelection::new(BEFORE_END, 0);
    let original = DocumentSnapshot::new("before", selection, 0, false)?;
    let original_clone = original.clone();
    let transaction = EditTransaction::new(&original, "after", ByteSelection::new(0, AFTER_END))?;
    let edited = transaction.apply(&original)?;
    assert_eq!(original, original_clone);
    assert_eq!(original.text(), "before");
    assert_eq!(original.selection(), selection);
    assert_eq!(edited.text(), "after");
    assert!(Arc::ptr_eq(&original.text, &original_clone.text));
    assert!(Arc::ptr_eq(&original.text, &transaction.before_text));
    assert!(Arc::ptr_eq(&edited.text, &transaction.after_text));
    assert!(!Arc::ptr_eq(&original.text, &edited.text));
    assert!(transaction.shares_payload_with(&transaction.clone()));
    Ok(())
}
