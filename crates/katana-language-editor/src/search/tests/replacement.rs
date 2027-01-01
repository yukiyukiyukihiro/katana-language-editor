use super::{options, snapshot};
use crate::editing::{ByteSelection, EditingHistory};
use crate::search::{SearchEngine, SearchOptions, SearchScope};
use std::error::Error;

mod unicode;

#[test]
fn current_replace_nonzero_capture_preserves_selection_and_history() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("a1 a2 a3", ByteSelection::new(7, 3), 7, false)?;
    let opts = SearchOptions {
        regex: true,
        ..options(SearchScope::Source)
    };
    let found = SearchEngine::search(&doc, r"a(\d)", opts)?;
    let tx = SearchEngine::replace_current(&doc, &found, 1, "b$1")?;
    let mut history = EditingHistory::new();
    let edited = history.apply(&doc, tx)?;
    assert_eq!(edited.text(), "a1 b2 a3");
    assert_eq!(edited.selection(), ByteSelection::new(7, 3));
    assert_eq!(edited.revision(), 8);
    assert_eq!((history.undo_len(), history.redo_len()), (1, 0));
    let undone = history.undo(&edited)?;
    assert_eq!(undone.text(), doc.text());
    assert_eq!(undone.selection(), ByteSelection::new(7, 3));
    assert_eq!(undone.revision(), 9);
    let redone = history.redo(&undone)?;
    assert_eq!(redone.text(), edited.text());
    assert_eq!(redone.selection(), ByteSelection::new(7, 3));
    assert_eq!(redone.revision(), 10);
    Ok(())
}

#[test]
fn replace_all_preserves_scalar_endpoints_inside_replaced_spans() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("abc abc", ByteSelection::new(2, 1), 1, false)?;
    let found = SearchEngine::search(&doc, "abc", options(SearchScope::Source))?;
    let edited = SearchEngine::replace_all(&doc, &found, "x")?.apply(&doc)?;
    assert_eq!(edited.text(), "x x");
    assert_eq!(edited.selection(), ByteSelection::new(2, 1));
    Ok(())
}

#[test]
fn selection_before_a_later_match_stays_before_it() -> Result<(), Box<dyn Error>> {
    let doc = snapshot(" abc", ByteSelection::new(0, 0), 1, false)?;
    let found = SearchEngine::search(&doc, "abc", options(SearchScope::Source))?;
    let edited = SearchEngine::replace_all(&doc, &found, "x")?.apply(&doc)?;
    assert_eq!(edited.selection(), ByteSelection::new(0, 0));
    Ok(())
}

#[test]
fn current_zero_width_replace_preserves_empty_selection() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("a", ByteSelection::new(0, 0), 1, false)?;
    let opts = SearchOptions {
        regex: true,
        ..options(SearchScope::Source)
    };
    let found = SearchEngine::search(&doc, "^", opts)?;
    let edited = SearchEngine::replace_current(&doc, &found, 0, "X")?.apply(&doc)?;
    assert_eq!(edited.text(), "Xa");
    assert_eq!(edited.selection(), ByteSelection::new(0, 0));
    Ok(())
}

#[test]
fn replace_all_zero_width_preserves_scalar_endpoints_not_after_affinity()
-> Result<(), Box<dyn Error>> {
    let doc = snapshot("ab ab", ByteSelection::new(0, 5), 1, false)?;
    let opts = SearchOptions {
        regex: true,
        ..options(SearchScope::Source)
    };
    let found = SearchEngine::search(&doc, r"\b", opts)?;
    let edited = SearchEngine::replace_all(&doc, &found, "X")?.apply(&doc)?;
    assert_eq!(found.matches().len(), 4);
    assert_eq!(edited.text(), "XabX XabX");
    assert_eq!(edited.selection(), ByteSelection::new(0, 5));
    Ok(())
}

#[test]
fn markdown_zero_width_replace_all_preserves_reversed_scalar_selection_and_undo()
-> Result<(), Box<dyn Error>> {
    let text = "[猫](https://example.test/cat) `dog`";
    let selection = ByteSelection::new(4, 1);
    let doc = snapshot(text, selection, 1, false)?;
    let opts = SearchOptions {
        regex: true,
        ..options(SearchScope::MarkdownText)
    };
    let found = SearchEngine::search(&doc, r"\b", opts)?;
    assert_eq!(found.matches().len(), 4);

    let mut history = EditingHistory::new();
    let edited = history.apply(&doc, SearchEngine::replace_all(&doc, &found, "X")?)?;
    assert_eq!(edited.text(), "[X猫X](https://example.test/cat) `XdogX`");
    assert_eq!(edited.selection(), ByteSelection::new(2, 1));
    assert!(edited.text().is_char_boundary(edited.selection().anchor));
    assert!(edited.text().is_char_boundary(edited.selection().focus));

    let undone = history.undo(&edited)?;
    assert_eq!(undone.text(), text);
    assert_eq!(undone.selection(), selection);
    Ok(())
}

#[test]
fn capture_expansion_preserves_each_endpoint_for_current_and_all() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("a1 a2", ByteSelection::new(5, 1), 4, false)?;
    let found = SearchEngine::search(
        &doc,
        r"a(\d)",
        options(SearchScope::Source).with_regex(true),
    )?;
    for (transaction, expected_text, expected_selection) in [
        (
            SearchEngine::replace_current(&doc, &found, 1, "日$1")?,
            "a1 日2",
            ByteSelection::new(7, 1),
        ),
        (
            SearchEngine::replace_all(&doc, &found, "日$1")?,
            "日1 日2",
            ByteSelection::new(9, 3),
        ),
    ] {
        let after = transaction.apply(&doc)?;
        assert_eq!(after.text(), expected_text);
        assert_eq!(after.selection(), expected_selection);
    }
    Ok(())
}
