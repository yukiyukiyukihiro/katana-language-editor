use super::{Outcome, State, TestResult, Trigger, assert_hit, input, search, with_fs};

#[test]
fn history_is_raw_unique_most_recent_first_and_bounded_at_ten() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"term")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        for index in 0..12 {
            search(&mut state, &workspace, &format!("term{index}"))?;
        }
        let expected: Vec<_> = (2..12).rev().map(|index| format!("term{index}")).collect();
        assert_eq!(state.history(), expected);
        search(&mut state, &workspace, "term5")?;
        let expected: Vec<_> = std::iter::once("term5".to_owned())
            .chain(expected.into_iter().filter(|term| term != "term5"))
            .collect();
        assert_eq!(state.history(), expected);
        assert_eq!(state.history().len(), 10);
        Ok(())
    })
}

#[test]
fn raw_whitespace_variants_remain_distinct_history_terms() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b" needle ")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        for query in ["needle", " needle", "needle ", "needle"] {
            search(&mut state, &workspace, query)?;
        }
        assert_eq!(state.history(), &["needle", "needle ", " needle"]);
        Ok(())
    })
}

#[test]
fn whitespace_query_searches_disk_but_is_not_remembered() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"a b")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "a")?;
        assert_eq!(search(&mut state, &workspace, " ")?, Outcome::Recomputed);
        assert_hit(&state, &path, 0, 1..2, "a b");
        assert_eq!(state.history(), &["a"]);
        assert_eq!(search(&mut state, &workspace, " ")?, Outcome::Unchanged);
        Ok(())
    })
}

#[test]
fn history_remove_is_exact_and_does_not_change_query_key_or_results() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, " needle")?;
        search(&mut state, &workspace, "needle")?;
        state.remove_history("needle");
        state.remove_history("missing");
        assert_eq!(state.history(), &[" needle"]);
        assert_hit(&state, &path, 0, 0..6, "needle");
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Unchanged
        );
        assert_eq!(state.history(), &[" needle"]);
        Ok(())
    })
}

#[test]
fn clear_history_retains_cache_until_explicit_recent_selection() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        state.clear_history();
        assert!(state.history().is_empty());
        assert_hit(&state, &path, 0, 0..6, "needle");
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Unchanged
        );
        assert!(state.history().is_empty());
        state.update(input("needle", &workspace), Trigger::HistorySelected)?;
        assert_eq!(state.history(), &["needle"]);
        Ok(())
    })
}
