use super::{options, snapshot};
use crate::editing::{ByteSelection, EditingHistory};
use crate::search::{SearchEngine, SearchScope};
use std::error::Error;

#[test]
fn many_matches_replace_in_one_pass_and_undo() -> Result<(), Box<dyn Error>> {
    const MATCHES: usize = 10_000;
    let text = std::iter::repeat_n("x", MATCHES)
        .collect::<Vec<_>>()
        .join(" ");
    let end = text.len();
    let doc = snapshot(&text, ByteSelection::new(end, end), 1, false)?;
    let found = SearchEngine::search(&doc, "x", options(SearchScope::Source))?;
    assert_eq!(found.matches().len(), MATCHES);
    let tx = SearchEngine::replace_all(&doc, &found, "yy")?;
    let mut history = EditingHistory::new();
    let edited = history.apply(&doc, tx)?;
    assert_eq!(edited.text().split_whitespace().count(), MATCHES);
    assert_eq!(edited.selection(), ByteSelection::new(end, end));
    assert_eq!(history.undo(&edited)?.text(), text);
    Ok(())
}
