use super::{Input, Options, Outcome, State, TestResult, Trigger, input, search, with_fs};
use crate::WorkspaceContentSearch;
use katana_language_editor::search::SearchError;

fn invalid(workspace: &super::Snapshot) -> Input<'_> {
    Input {
        options: Options::new().with_regex(true),
        ..input("[", workspace)
    }
}

#[test]
fn invalid_regex_replaces_results_and_remembers_raw_query_with_typed_validation() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md", "missing.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert_eq!(state.report().hits.len(), 1);
        assert_eq!(state.report().unreadable.len(), 1);
        let direct = WorkspaceContentSearch::search(&[], "[", invalid(&workspace).options, 50);
        assert_eq!(
            state.update(invalid(&workspace), Trigger::Passive)?,
            Outcome::InvalidQuery
        );
        assert!(state.report().hits.is_empty());
        assert!(state.report().unreadable.is_empty());
        assert!(matches!(state.validation(), Some(SearchError::Regex(_))));
        assert_eq!(
            state.validation().map(ToString::to_string),
            direct.err().map(|e| e.to_string())
        );
        assert_eq!(state.history(), &["[", "needle"]);
        Ok(())
    })
}

#[test]
fn invalid_regex_same_key_submit_is_unchanged_but_selection_remembers_again() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        state.update(invalid(&workspace), Trigger::InputChanged)?;
        state.remove_history("[");
        assert_eq!(
            state.update(invalid(&workspace), Trigger::Submitted)?,
            Outcome::Unchanged
        );
        assert!(state.history().is_empty());
        assert!(matches!(state.validation(), Some(SearchError::Regex(_))));
        assert_eq!(
            state.update(invalid(&workspace), Trigger::HistorySelected)?,
            Outcome::InvalidQuery
        );
        assert_eq!(state.history(), &["["]);
        Ok(())
    })
}

#[test]
fn empty_passive_does_not_clear_current_validation() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        state.update(invalid(&workspace), Trigger::InputChanged)?;
        assert_eq!(search(&mut state, &workspace, "")?, Outcome::Unchanged);
        assert!(matches!(state.validation(), Some(SearchError::Regex(_))));
        assert_eq!(state.history(), &["["]);
        assert_eq!(
            state.update(invalid(&workspace), Trigger::Submitted)?,
            Outcome::Unchanged
        );
        Ok(())
    })
}

#[test]
fn explicit_empty_clears_validation_without_clearing_history() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        state.update(invalid(&workspace), Trigger::Passive)?;
        assert_eq!(
            state.update(input("", &workspace), Trigger::InputChanged)?,
            Outcome::Cleared
        );
        assert!(state.validation().is_none());
        assert_eq!(state.history(), &["["]);
        Ok(())
    })
}

#[test]
fn missing_workspace_clears_validation_without_compiling_or_remembering() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        state.update(invalid(&workspace), Trigger::Passive)?;
        state.clear_history();
        let absent = Input {
            workspace: None,
            ..invalid(&workspace)
        };
        assert_eq!(state.update(absent, Trigger::Passive)?, Outcome::Cleared);
        assert!(state.validation().is_none());
        assert!(state.history().is_empty());
        assert!(state.key.is_none());
        Ok(())
    })
}

#[test]
fn successful_search_clears_validation_and_preserves_invalid_history() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        state.update(invalid(&workspace), Trigger::Passive)?;
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Recomputed
        );
        assert!(state.validation().is_none());
        assert_eq!(state.history(), &["needle", "["]);
        assert_eq!(state.report().hits.len(), 1);
        Ok(())
    })
}

#[test]
fn outer_clear_retains_validation_and_history_then_nonempty_passive_refreshes() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        state.update(invalid(&workspace), Trigger::Passive)?;
        let diagnostic = state.validation().map(ToString::to_string);
        state.clear_workspace_results();
        assert!(state.key.is_none());
        assert!(state.report().hits.is_empty());
        assert!(state.report().unreadable.is_empty());
        assert_eq!(state.validation().map(ToString::to_string), diagnostic);
        assert_eq!(state.history(), &["["]);
        assert_eq!(
            state.update(invalid(&workspace), Trigger::Passive)?,
            Outcome::InvalidQuery
        );
        Ok(())
    })
}

#[test]
fn history_only_operations_preserve_validation_and_current_key() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        state.update(invalid(&workspace), Trigger::Passive)?;
        let diagnostic = state.validation().map(ToString::to_string);
        state.remove_history("[");
        state.clear_history();
        assert_eq!(state.validation().map(ToString::to_string), diagnostic);
        assert_eq!(
            state.update(invalid(&workspace), Trigger::Submitted)?,
            Outcome::Unchanged
        );
        assert!(state.history().is_empty());
        Ok(())
    })
}
