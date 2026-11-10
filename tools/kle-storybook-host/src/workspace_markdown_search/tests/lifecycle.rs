use super::{Input, Outcome, State, TestResult, Trigger, assert_hit, input, search, with_fs};

#[test]
fn empty_passive_preserves_existing_results_key_and_history() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert_eq!(search(&mut state, &workspace, "")?, Outcome::Unchanged);
        assert_hit(&state, &path, 0, 0..6, "needle");
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Unchanged
        );
        assert_eq!(state.history(), &["needle"]);
        Ok(())
    })
}

#[test]
fn initial_empty_passive_does_not_register_a_key() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        assert_eq!(search(&mut state, &workspace, "")?, Outcome::Unchanged);
        assert!(state.key.is_none());
        assert!(state.report().hits.is_empty());
        assert!(state.report().unreadable.is_empty());
        assert!(state.history().is_empty());
        assert!(state.validation().is_none());
        Ok(())
    })
}

#[test]
fn empty_query_precedes_missing_workspace_and_registers_the_empty_key() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        let empty = Input {
            workspace: None,
            ..input("", &workspace)
        };
        assert_eq!(
            state.update(empty, Trigger::InputChanged)?,
            Outcome::Cleared
        );
        assert!(state.key.is_some());
        assert_eq!(state.update(empty, Trigger::Passive)?, Outcome::Unchanged);
        assert_eq!(state.update(empty, Trigger::Submitted)?, Outcome::Unchanged);
        assert_eq!(state.history(), &["needle"]);
        Ok(())
    })
}

#[test]
fn nonempty_without_workspace_clears_and_remains_unregistered_each_frame() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        let absent = Input {
            workspace: None,
            ..input("different", &workspace)
        };
        for trigger in [Trigger::Passive, Trigger::Submitted, Trigger::Passive] {
            assert_eq!(state.update(absent, trigger)?, Outcome::Cleared);
            assert!(state.key.is_none());
            assert!(state.report().hits.is_empty());
            assert!(state.validation().is_none());
            assert_eq!(state.history(), &["needle"]);
        }
        Ok(())
    })
}

#[test]
fn leaving_and_returning_to_workspace_reloads_the_current_disk() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle before")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        let absent = Input {
            workspace: None,
            ..input("needle", &workspace)
        };
        state.update(absent, Trigger::Passive)?;
        fixture.write("doc.md", b"needle returned")?;
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Recomputed
        );
        assert_hit(&state, &path, 0, 0..6, "needle returned");
        assert_eq!(state.history(), &["needle"]);
        Ok(())
    })
}

#[test]
fn outer_clear_preserves_history_and_next_passive_uses_new_tree() -> TestResult {
    with_fs(|fixture| {
        fixture.write("old.md", b"needle old")?;
        let path = fixture.write("new.md", b"needle new")?;
        let before = fixture.snapshot(&["old.md", "missing.md"]);
        let after = fixture.snapshot(&["new.md"]);
        let mut state = State::default();
        search(&mut state, &before, "needle")?;
        assert_eq!(state.report().unreadable.len(), 1);
        state.clear_workspace_results();
        assert!(state.key.is_none());
        assert!(state.report().hits.is_empty());
        assert!(state.report().unreadable.is_empty());
        assert_eq!(state.history(), &["needle"]);
        assert_eq!(search(&mut state, &after, "needle")?, Outcome::Recomputed);
        assert_hit(&state, &path, 0, 0..6, "needle new");
        Ok(())
    })
}
