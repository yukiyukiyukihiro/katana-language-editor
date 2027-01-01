use super::QueryHistory;

const RETAINED_QUERY_CAPACITY: usize = 4;

#[test]
fn remember_preserves_raw_exact_distinct_terms_and_capacity_rules() {
    let mut history = QueryHistory::new();
    history.remember(" alpha ", usize::MAX);
    history.remember("alpha", usize::MAX);
    history.remember("Alpha", usize::MAX);
    history.remember("a\u{301}", usize::MAX);
    history.remember("á", usize::MAX);
    history.remember("⭐️", usize::MAX);
    history.remember("⭐", usize::MAX);
    history.remember("☆", usize::MAX);
    assert_eq!(
        history.terms(),
        &[
            "☆", "⭐", "⭐️", "á", "a\u{301}", "Alpha", "alpha", " alpha "
        ]
    );

    assert_remember_capacity_rules(&mut history);
}

fn assert_remember_capacity_rules(history: &mut QueryHistory) {
    let before = history.terms().to_owned();
    history.remember("", 0);
    history.remember("  ", 0);
    history.remember("\u{2003}\u{00a0}", 0);
    assert_eq!(history.terms(), before);
    history.remember("new", 0);
    assert!(history.terms().is_empty());

    history.remember("first", RETAINED_QUERY_CAPACITY);
    history.remember("second", RETAINED_QUERY_CAPACITY);
    history.remember("third", 2);
    assert_eq!(history.terms(), &["third", "second"]);
    history.remember("second", RETAINED_QUERY_CAPACITY);
    assert_eq!(history.terms(), &["second", "third"]);
}

#[test]
fn remove_clear_and_clone_are_independent_and_idempotent() {
    let mut history = QueryHistory::new();
    history.remember("x", RETAINED_QUERY_CAPACITY);
    history.remember(" x", RETAINED_QUERY_CAPACITY);
    history.remember("x", RETAINED_QUERY_CAPACITY);
    let mut clone = history.clone();
    clone.remove("missing");
    clone.remove("x");
    assert_eq!(clone.terms(), &[" x"]);
    assert_eq!(history.terms(), &["x", " x"]);
    clone.clear();
    clone.clear();
    assert!(clone.terms().is_empty());
    history.remove(" x");
    history.remove(" x");
    assert_eq!(history.terms(), &["x"]);
    history.clear();
    history.clear();
    assert!(history.terms().is_empty());
}

#[test]
fn default_and_new_are_empty() {
    assert_eq!(QueryHistory::new(), QueryHistory::default());
    assert!(QueryHistory::new().terms().is_empty());
}

#[test]
fn capacity_one_and_modal_capacity_ten_have_exact_oldest_eviction() {
    let mut history = QueryHistory::new();
    history.remember("first", 1);
    history.remember("second", 1);
    assert_eq!(history.terms(), &["second"]);
    history.clear();
    for term in ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"] {
        history.remember(term, 10);
    }
    assert_eq!(
        history.terms(),
        &["10", "9", "8", "7", "6", "5", "4", "3", "2", "1"]
    );
    history.remember("5", 10);
    assert_eq!(
        history.terms(),
        &["5", "10", "9", "8", "7", "6", "4", "3", "2", "1"]
    );
}
