use super::{options, snapshot};
use crate::editing::ByteSelection;
use crate::search::{SearchEngine, SearchScope};
use std::error::Error;

#[test]
fn source_options_unicode_and_navigation_wrap() -> Result<(), Box<dyn Error>> {
    let doc = snapshot("cat catalog Cat⭐️猫猫", ByteSelection::new(0, 0), 2, false)?;
    let mut opts = options(SearchScope::Source);
    opts.whole_word = true;
    let found = SearchEngine::search(&doc, "cat", opts)?;
    assert_eq!(found.matches().len(), 2);
    assert_eq!(found.next(Some(0))?, Some(1));
    assert_eq!(found.next(Some(1))?, Some(0));
    assert_eq!(found.previous(Some(0))?, Some(1));
    opts.case_sensitive = true;
    assert_eq!(SearchEngine::search(&doc, "cat", opts)?.matches().len(), 1);
    let cats = SearchEngine::search(&doc, "猫", options(SearchScope::Source))?;
    assert_eq!(&doc.text()[cats.matches()[0].range.clone()], "猫");
    let star = SearchEngine::search(&doc, "⭐️", options(SearchScope::Source))?;
    assert_eq!(&doc.text()[star.matches()[0].range.clone()], "⭐️");
    Ok(())
}
