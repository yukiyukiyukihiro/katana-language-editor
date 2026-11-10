use super::{options, snapshot};
use crate::editing::{ByteSelection, DocumentSnapshot, EditTransaction, EditingHistory};
use crate::search::{SearchEngine, SearchError, SearchScope};
use std::error::Error;

#[test]
fn same_current_replacement_preserves_selection_outside_match() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("match elsewhere", ByteSelection::new(15, 8), 12, false)?;
    let found = SearchEngine::search(&doc, "match", options(SearchScope::Source))?;
    let transaction = SearchEngine::replace_current(&doc, &found, 0, "match")?;
    let mut history = EditingHistory::new();
    let after = history.apply(&doc, transaction)?;
    assert_eq!(after, doc);
    assert_eq!(history.undo_len(), 0);
    assert_eq!(history.redo_len(), 0);
    Ok(())
}

#[test]
fn same_current_all_and_no_matches_preserve_existing_undo_and_redo() -> Result<(), Box<dyn Error>> {
    for (query, replacement, current, regex) in [
        ("match", "match", true, false),
        ("match", "match", false, false),
        ("(match)", "$1", true, true),
        ("(match)", "$1", false, true),
        ("missing", "日⭐️", false, false),
    ] {
        let (doc, mut history) = history_with_redo()?;
        let found =
            SearchEngine::search(&doc, query, options(SearchScope::Source).with_regex(regex))?;
        let transaction = if current {
            SearchEngine::replace_current(&doc, &found, 0, replacement)?
        } else {
            SearchEngine::replace_all(&doc, &found, replacement)?
        };
        let after = history.apply(&doc, transaction)?;
        assert_eq!(after, doc);
        assert_eq!((history.undo_len(), history.redo_len()), (1, 1));
        let redone = history.redo(&after)?;
        assert_eq!(redone.text(), "match someplace");
        assert_eq!(redone.selection(), ByteSelection::new(8, 15));
        assert_eq!(redone.revision(), 16);
    }
    Ok(())
}

#[test]
fn current_without_matches_still_rejects_the_index() -> Result<(), Box<dyn Error>> {
    let (doc, history) = history_with_redo()?;
    let found = SearchEngine::search(&doc, "missing", options(SearchScope::Source))?;
    assert!(matches!(
        SearchEngine::replace_current(&doc, &found, 0, ""),
        Err(SearchError::InvalidMatchIndex(0))
    ));
    assert_eq!(doc.text(), "match elsewhere");
    assert_eq!(doc.selection(), ByteSelection::new(15, 8));
    assert_eq!((history.undo_len(), history.redo_len()), (1, 1));
    Ok(())
}

fn history_with_redo() -> Result<(DocumentSnapshot, EditingHistory), Box<dyn Error>> {
    let initial = snapshot("other elsewhere", ByteSelection::new(15, 8), 12, false)?;
    let mut history = EditingHistory::new();
    let first = EditTransaction::new(&initial, "match elsewhere", initial.selection())?;
    let doc = history.apply(&initial, first)?;
    let second = EditTransaction::new(&doc, "match someplace", ByteSelection::new(8, 15))?;
    let changed = history.apply(&doc, second)?;
    let doc = history.undo(&changed)?;
    assert_eq!(doc.revision(), 15);
    assert_eq!((history.undo_len(), history.redo_len()), (1, 1));
    Ok((doc, history))
}
