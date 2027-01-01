use katana_core::search::SearchHistory;
use katana_language_editor::search::query_history::QueryHistory;

enum Action {
    Remember,
    Remove,
    Clear,
}

const ACTIONS: [(Action, &str, usize); 24] = [
    (Action::Remember, "  ", 0),
    (Action::Remember, "alpha", 5),
    (Action::Remember, " alpha ", 5),
    (Action::Remember, "alpha", 3),
    (Action::Remember, "Alpha", 2),
    (Action::Remember, "\u{2003}", 0),
    (Action::Remember, "⭐️", 10),
    (Action::Remember, "⭐", usize::MAX),
    (Action::Remove, "absent", 0),
    (Action::Remove, "alpha", 0),
    (Action::Clear, "", 0),
    (Action::Remove, "", 0),
    (Action::Remember, "after clear", 1),
    (Action::Remember, "second", 0),
    (Action::Remember, " raw ", 10),
    (Action::Remove, "raw", 0),
    (Action::Remember, "raw", 10),
    (Action::Remove, " raw ", 0),
    (Action::Clear, "", 0),
    (Action::Clear, "", 0),
    (Action::Remember, "a\u{301}", 10),
    (Action::Remember, "á", 10),
    (Action::Remember, "⭐️", 10),
    (Action::Remember, "☆", 10),
];

impl Action {
    fn apply(
        self,
        term: &str,
        max_items: usize,
        actual: &mut QueryHistory,
        reference: &mut SearchHistory,
    ) {
        match self {
            Self::Remember => {
                actual.remember(term, max_items);
                reference.push_term(term.to_owned(), max_items);
            }
            Self::Remove => {
                actual.remove(term);
                reference.remove_term(term);
            }
            Self::Clear => {
                actual.clear();
                reference.clear();
            }
        }
    }
}

#[test]
fn query_history_matches_pinned_reference_after_each_operation() {
    let mut actual = QueryHistory::new();
    let mut reference = SearchHistory::default();
    for (step, (action, term, max_items)) in ACTIONS.into_iter().enumerate() {
        action.apply(term, max_items, &mut actual, &mut reference);
        assert_eq!(
            actual.terms(),
            reference.recent_terms.as_slice(),
            "step {step}, term {term:?}, limit {max_items}"
        );
    }
}
