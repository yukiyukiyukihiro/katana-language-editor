use super::{Options, Outcome, State, TestResult, Trigger, assert_hit, input, search, with_fs};
use std::fs;

#[test]
fn disk_changes_alone_do_not_invalidate_the_key() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("doc.md", b"needle before")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Recomputed
        );
        fixture.write("doc.md", b"needle after")?;
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Unchanged
        );
        assert_hit(&state, &path, 0, 0..6, "needle before");
        assert_eq!(fs::read(path)?, b"needle after");
        Ok(())
    })
}

#[test]
fn tree_changes_alone_do_not_invalidate_the_key() -> TestResult {
    with_fs(|fixture| {
        let path = fixture.write("a.md", b"needle a")?;
        fixture.write("b.md", b"needle b")?;
        let before = fixture.snapshot(&["a.md"]);
        let after = fixture.snapshot(&["b.md"]);
        let mut state = State::default();
        search(&mut state, &before, "needle")?;
        assert_eq!(search(&mut state, &after, "needle")?, Outcome::Unchanged);
        assert_hit(&state, &path, 0, 0..6, "needle a");
        Ok(())
    })
}

#[test]
fn each_of_the_three_flags_is_part_of_the_key() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle NEEDLE needles")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        for flags in [
            Options::new().with_case_sensitive(true),
            Options::new().with_whole_word(true),
            Options::new().with_regex(true),
        ] {
            let mut state = State::default();
            search(&mut state, &workspace, "needle")?;
            let changed = super::Input {
                options: flags,
                ..input("needle", &workspace)
            };
            assert_eq!(
                state.update(changed, Trigger::Passive)?,
                Outcome::Recomputed
            );
            assert_eq!(state.update(changed, Trigger::Passive)?, Outcome::Unchanged);
        }
        Ok(())
    })
}

#[test]
fn raw_query_not_normalized_query_is_the_key() -> TestResult {
    with_fs(|fixture| {
        fixture.write("doc.md", b"needle NEEDLE")?;
        let workspace = fixture.snapshot(&["doc.md"]);
        let mut state = State::default();
        for query in ["needle", "NEEDLE", " needle", "needle "] {
            assert_eq!(search(&mut state, &workspace, query)?, Outcome::Recomputed);
            assert_eq!(search(&mut state, &workspace, query)?, Outcome::Unchanged);
        }
        assert_eq!(state.history(), &["needle ", " needle", "NEEDLE", "needle"]);
        Ok(())
    })
}

#[test]
fn changed_root_with_same_query_reloads_actual_disk() -> TestResult {
    with_fs(|fixture| {
        let a = fixture.write("a/doc.md", b"needle a")?;
        let b = fixture.write("b/doc.md", b"needle b")?;
        let mut workspace = fixture.snapshot(&["a/doc.md"]);
        let mut state = State::default();
        search(&mut state, &workspace, "needle")?;
        assert_hit(&state, &a, 0, 0..6, "needle a");
        workspace.root = fixture.root().join("b");
        workspace.tree = fixture.snapshot(&["b/doc.md"]).tree;
        assert_eq!(
            search(&mut state, &workspace, "needle")?,
            Outcome::Recomputed
        );
        assert_hit(&state, &b, 0, 0..6, "needle b");
        Ok(())
    })
}
