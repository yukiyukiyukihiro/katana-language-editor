use super::{options, snapshot};
use crate::editing::{ByteSelection, EditingError};
use crate::search::{SearchEngine, SearchError, SearchOptions, SearchScope};
use std::error::Error;

#[test]
fn empty_query_invalid_regex_and_missing_match_are_explicit() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("abc", ByteSelection::new(0, 0), 1, false)?;
    assert!(
        SearchEngine::search(&doc, "", options(SearchScope::Source))?
            .matches()
            .is_empty()
    );
    let opts = SearchOptions {
        regex: true,
        ..options(SearchScope::Source)
    };
    assert!(matches!(
        SearchEngine::search(&doc, "(", opts),
        Err(SearchError::Regex(_))
    ));
    let empty = SearchEngine::search(&doc, "z", options(SearchScope::Source))?;
    assert_eq!(empty.next(None)?, None);
    assert!(matches!(
        empty.next(Some(0)),
        Err(SearchError::InvalidMatchIndex(0))
    ));
    Ok(())
}

#[test]
fn stale_results_reject_edits() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("abc", ByteSelection::new(0, 0), 1, false)?;
    let found = SearchEngine::search(&doc, "a", options(SearchScope::Source))?;
    let changed = snapshot("abc", ByteSelection::new(0, 0), 2, false)?;
    assert!(matches!(
        SearchEngine::replace_all(&changed, &found, "x"),
        Err(SearchError::StaleResults)
    ));
    assert!(matches!(
        SearchEngine::replace_current(&changed, &found, 0, "a"),
        Err(SearchError::StaleResults)
    ));
    let changed_text = snapshot("abd", ByteSelection::new(0, 0), 1, false)?;
    assert!(matches!(
        SearchEngine::replace_current(&changed_text, &found, 0, "a"),
        Err(SearchError::StaleResults)
    ));
    assert!(matches!(
        SearchEngine::replace_all(&changed_text, &found, "a"),
        Err(SearchError::StaleResults)
    ));
    Ok(())
}

#[test]
fn readonly_documents_reject_even_noop_edits() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("abc", ByteSelection::new(0, 0), 1, false)?;
    let found = SearchEngine::search(&doc, "a", options(SearchScope::Source))?;
    let read_only = snapshot("abc", ByteSelection::new(0, 0), 1, true)?;
    assert!(matches!(
        SearchEngine::replace_all(&read_only, &found, "x"),
        Err(SearchError::Editing(EditingError::ReadOnly))
    ));
    assert!(matches!(
        SearchEngine::replace_current(&read_only, &found, 0, "a"),
        Err(SearchError::Editing(EditingError::ReadOnly))
    ));
    assert!(matches!(
        SearchEngine::replace_all(&read_only, &found, "a"),
        Err(SearchError::Editing(EditingError::ReadOnly))
    ));
    let missing = SearchEngine::search(&read_only, "missing", options(SearchScope::Source))?;
    assert!(matches!(
        SearchEngine::replace_all(&read_only, &missing, ""),
        Err(SearchError::Editing(EditingError::ReadOnly))
    ));
    Ok(())
}
