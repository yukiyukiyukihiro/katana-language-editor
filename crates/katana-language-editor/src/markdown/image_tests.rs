use crate::editing::{
    ByteSelection, DocumentSnapshot, EditTransaction, EditingError, EditingHistory,
};

use super::super::MarkdownEditor;

const ASCII_INSERTION_END: usize = 30;
const UNICODE_INSERTION_END: usize = 24;
const UNICODE_PREFIX_INSERTION_END: usize = 17;

#[test]
fn inserts_ascii_reference_and_advances_selection_and_revision() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("before after", ByteSelection::new(7, 12), 4, false)?;
    let transaction = MarkdownEditor::insert_image(&before, "assets/picture.png")?;
    let after = transaction.apply(&before)?;
    assert_eq!(after.text(), "before ![](assets/picture.png)");
    assert_eq!(
        after.selection(),
        ByteSelection::new(ASCII_INSERTION_END, ASCII_INSERTION_END)
    );
    assert_eq!(after.revision(), 5);
    Ok(())
}

#[test]
fn replaces_forward_and_reversed_unicode_selections() -> Result<(), EditingError> {
    let forward = DocumentSnapshot::new("前old後", ByteSelection::new(3, 6), 0, false)?;
    let replaced = MarkdownEditor::insert_image(&forward, "画像⭐️.png")?.apply(&forward)?;
    assert_eq!(replaced.text(), "前![](画像⭐️.png)後");
    assert_eq!(
        replaced.selection(),
        ByteSelection::new(UNICODE_INSERTION_END, UNICODE_INSERTION_END)
    );
    let reversed = DocumentSnapshot::new("前old後", ByteSelection::new(6, 3), 8, false)?;
    let replaced = MarkdownEditor::insert_image(&reversed, "画像⭐️.png")?.apply(&reversed)?;
    assert_eq!(replaced.text(), "前![](画像⭐️.png)後");
    assert_eq!(
        replaced.selection(),
        ByteSelection::new(UNICODE_INSERTION_END, UNICODE_INSERTION_END)
    );
    assert_eq!(replaced.revision(), 9);
    Ok(())
}

#[test]
fn preserves_reference_special_characters_verbatim() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("", ByteSelection::new(0, 0), 0, false)?;
    let after = MarkdownEditor::insert_image(&before, "a (b) %20#?&[x]")?.apply(&before)?;
    assert_eq!(after.text(), "![](a (b) %20#?&[x])");
    Ok(())
}

#[test]
fn rejects_read_only_without_changing_snapshot() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("unchanged", ByteSelection::new(2, 5), 7, true)?;
    assert_eq!(
        MarkdownEditor::insert_image(&before, "asset.png"),
        Err(EditingError::ReadOnly)
    );
    assert_eq!(before.text(), "unchanged");
    assert_eq!(before.selection(), ByteSelection::new(2, 5));
    assert_eq!(before.revision(), 7);
    Ok(())
}

#[test]
fn stale_apply_does_not_consume_history() -> Result<(), EditingError> {
    let initial = DocumentSnapshot::new("abc", ByteSelection::new(1, 2), 2, false)?;
    let mut history = EditingHistory::new();
    let before = history.apply(&initial, EditTransaction::replace_selection(&initial, "B")?)?;
    let transaction = MarkdownEditor::insert_image(&before, "x.png")?;
    let stale = DocumentSnapshot::new("aBc", ByteSelection::new(2, 2), 4, false)?;
    assert_eq!(
        history.apply(&stale, transaction.clone()),
        Err(EditingError::StaleRevision {
            expected: 3,
            actual: 4
        })
    );
    assert_eq!(history.undo_len(), 1);
    assert_eq!(history.redo_len(), 0);
    let inserted = history.apply(&before, transaction)?;
    assert_eq!(inserted.text(), "aB![](x.png)c");
    assert_eq!(history.undo_len(), 2);
    Ok(())
}

#[test]
fn rejects_revision_overflow() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("a", ByteSelection::new(1, 1), u64::MAX, false)?;
    let transaction = MarkdownEditor::insert_image(&before, "x.png")?;
    assert_eq!(
        transaction.apply(&before),
        Err(EditingError::RevisionOverflow)
    );
    Ok(())
}

#[test]
fn undo_redo_restore_exact_text_and_directional_selection() -> Result<(), EditingError> {
    let before = DocumentSnapshot::new("前old後", ByteSelection::new(6, 3), 0, false)?;
    let transaction = MarkdownEditor::insert_image(&before, "asset.png")?;
    let mut history = EditingHistory::new();
    let inserted = history.apply(&before, transaction)?;
    assert_eq!(inserted.text(), "前![](asset.png)後");
    assert_eq!(
        inserted.selection(),
        ByteSelection::new(UNICODE_PREFIX_INSERTION_END, UNICODE_PREFIX_INSERTION_END)
    );
    let undone = history.undo(&inserted)?;
    assert_eq!(undone.text(), "前old後");
    assert_eq!(undone.selection(), ByteSelection::new(6, 3));
    let redone = history.redo(&undone)?;
    assert_eq!(redone.text(), "前![](asset.png)後");
    assert_eq!(
        redone.selection(),
        ByteSelection::new(UNICODE_PREFIX_INSERTION_END, UNICODE_PREFIX_INSERTION_END)
    );
    Ok(())
}
