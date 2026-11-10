use super::{Outcome, State, TestResult, Trigger, assert_hit, input, search, with_fs};

const ORDINARY: [Trigger; 4] = [
    Trigger::Passive,
    Trigger::InputChanged,
    Trigger::HistoryNavigated,
    Trigger::Submitted,
];
const EXPLICIT: [Trigger; 4] = [
    Trigger::InputChanged,
    Trigger::HistoryNavigated,
    Trigger::Submitted,
    Trigger::HistorySelected,
];

#[test]
fn every_ordinary_trigger_preserves_same_key_even_after_disk_changes() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle before")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        fixture.write("doc.md", b"needle after")?;
        for trigger in ORDINARY {
            assert_eq!(
                state.update(input("needle", &workspace), trigger)?,
                Outcome::Unchanged
            );
            assert_hit(&state, &path, 0, 0..6, "needle before");
        }
        Ok(())
    })
}

#[test]
fn every_ordinary_trigger_preserves_the_same_empty_key() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        assert_eq!(
            state.update(input("", &workspace), Trigger::InputChanged)?,
            Outcome::Cleared
        );
        for trigger in ORDINARY {
            assert_eq!(
                state.update(input("", &workspace), trigger)?,
                Outcome::Unchanged
            );
            assert!(state.report().hits.is_empty());
            assert!(state.report().unreadable.is_empty());
            assert!(state.validation().is_none());
            assert!(state.history().is_empty());
        }
        Ok(())
    })
}

#[test]
fn every_trigger_refreshes_a_changed_nonempty_key() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        for trigger in ORDINARY.into_iter().chain([Trigger::HistorySelected]) {
            let mut state = State::default();
            search(&mut state, &workspace, "absent")?;
            assert_eq!(
                state.update(input("needle", &workspace), trigger)?,
                Outcome::Recomputed
            );
            assert_hit(&state, &path, 0, 0..6, "needle");
            assert_eq!(state.history(), &["needle", "absent"]);
        }
        Ok(())
    })
}

#[test]
fn history_selection_forces_same_key_disk_refresh() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle before")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        fixture.write("doc.md", b"needle after")?;
        let outcome = state.update(input("needle", &workspace), Trigger::HistorySelected)?;
        assert_eq!(outcome, Outcome::Recomputed);
        assert_hit(&state, &path, 0, 0..6, "needle after");
        assert_eq!(state.history(), &["needle"]);
        Ok(())
    })
}

#[test]
fn ordinary_update_then_recent_selection_refreshes_in_caller_order() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"first")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        state.update(input("first", &workspace), Trigger::InputChanged)?;
        fixture.write("doc.md", b"second")?;
        state.update(input("second", &workspace), Trigger::HistorySelected)?;
        assert_hit(&state, &path, 0, 0..6, "second");
        assert_eq!(state.history(), &["second", "first"]);
        Ok(())
    })
}

#[test]
fn empty_changed_key_refreshes_for_all_explicit_triggers() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        for trigger in EXPLICIT {
            let mut state = State::default();
            search(&mut state, &workspace, "needle")?;
            assert_eq!(
                state.update(input("", &workspace), trigger)?,
                Outcome::Cleared
            );
            assert!(state.report().hits.is_empty());
            assert!(state.validation().is_none());
            assert_eq!(state.history(), &["needle"]);
        }
        Ok(())
    })
}

#[test]
fn history_selection_forces_clear_even_for_the_same_empty_key() -> TestResult {
    with_fs(|fixture| {
        let workspace = fixture.snapshot(&[]);
        let mut state = State::default();
        state.update(input("", &workspace), Trigger::InputChanged)?;
        assert_eq!(
            state.update(input("", &workspace), Trigger::Submitted)?,
            Outcome::Unchanged
        );
        assert_eq!(
            state.update(input("", &workspace), Trigger::HistorySelected)?,
            Outcome::Cleared
        );
        Ok(())
    })
}
