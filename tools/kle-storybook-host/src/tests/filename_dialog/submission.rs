use super::rejected::assert_unchanged;
use super::{
    FilenameDialogSession, FilenameEntry, FilenameSearchOutcome, FilenameWorkspace,
    KucDialogTarget, PathBuf, REVISION, SelectionDialogEvent, SelectionDialogOperation, apply,
    event, include, mode, paths, query, workspace,
};
use crate::FilenameDialogInputError;

fn search_requested() -> SelectionDialogEvent {
    event(SelectionDialogOperation::SearchRequested { mode: mode() })
}

#[test]
fn query_and_search_request_share_one_frame_evaluation() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    let tree = workspace();
    assert_eq!(
        apply(
            &mut session,
            &[query("a"), include(r"\.md$"), search_requested()],
            &tree,
        )?,
        FilenameSearchOutcome::Recomputed
    );
    assert_eq!(session.search().results(), paths(&["a.rs", "a.md", "A.rs"]));
    Ok(())
}

#[test]
fn unchanged_search_request_retains_the_cached_results() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    let tree = workspace();
    apply(&mut session, &[query("a")], &tree)?;
    let replacement = FilenameWorkspace {
        root: tree.root,
        tree: vec![FilenameEntry::File(PathBuf::from("workspace/another.rs"))],
    };

    assert_eq!(
        apply(&mut session, &[search_requested()], &replacement)?,
        FilenameSearchOutcome::Unchanged
    );
    assert_eq!(session.search().results(), paths(&["a.rs", "a.md", "A.rs"]));
    Ok(())
}

fn invalid_requests() -> [SelectionDialogEvent; 3] {
    let mut older = search_requested();
    older.revision -= 1;
    let mut newer = search_requested();
    newer.revision += 1;
    [
        older,
        newer,
        event(SelectionDialogOperation::SearchRequested {
            mode: KucDialogTarget::from_opaque_bytes(b"other-mode"),
        }),
    ]
}

#[test]
fn stale_or_wrong_mode_request_rejects_the_mixed_frame() -> Result<(), String> {
    for invalid_request in invalid_requests() {
        let mut session = FilenameDialogSession::default();
        let tree = workspace();
        apply(&mut session, &[query("a")], &tree)?;
        let expected = if invalid_request.revision == REVISION {
            FilenameDialogInputError::UnknownMode
        } else {
            FilenameDialogInputError::StaleRevision {
                expected: REVISION,
                received: invalid_request.revision,
            }
        };

        assert_eq!(
            session.apply_input_frame(&[query("changed"), invalid_request], REVISION, Some(&tree),),
            Err(expected)
        );
        assert_unchanged(&session);
    }
    Ok(())
}

#[test]
fn empty_search_request_evaluates_and_clears_the_empty_query() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    assert_eq!(
        apply(&mut session, &[search_requested()], &workspace())?,
        FilenameSearchOutcome::Cleared
    );
    assert!(session.search().results().is_empty());
    Ok(())
}
