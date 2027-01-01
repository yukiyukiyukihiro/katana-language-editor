use super::*;
use crate::FilenameDialogInputError;

fn expected_error(operation: &SelectionDialogOperation) -> FilenameDialogInputError {
    match operation {
        SelectionDialogOperation::QueryChanged { .. } => FilenameDialogInputError::UnknownMode,
        SelectionDialogOperation::OptionChanged { .. } => FilenameDialogInputError::UnknownOption,
        _ => FilenameDialogInputError::UnsupportedOperation,
    }
}

fn invalid_operations() -> Vec<SelectionDialogOperation> {
    vec![
        SelectionDialogOperation::QueryChanged {
            mode: KucDialogTarget::from_opaque_bytes(b"other-mode"),
            value: "changed".into(),
        },
        SelectionDialogOperation::OptionChanged {
            mode: mode(),
            option: KucDialogTarget::from_opaque_bytes(b"other-option"),
            selected: true,
        },
        SelectionDialogOperation::Cancelled,
        SelectionDialogOperation::ResultSelected {
            mode: mode(),
            target: KucDialogTarget::from_opaque_bytes(b"unknown-result"),
        },
    ]
}

pub(super) fn assert_unchanged(session: &FilenameDialogSession) {
    assert_eq!(session.query(), "a");
    assert!(session.include().is_empty());
    assert!(session.exclude().is_empty());
    assert!(!session.options().case_sensitive);
    assert!(!session.options().whole_word);
    assert!(!session.options().regex);
    assert_eq!(session.search().results(), paths(&["a.rs", "a.md", "A.rs"]));
    assert!(session.search().plan().query_error().is_none());
}

#[test]
fn invalid_later_operation_does_not_partially_apply_earlier_input() -> Result<(), String> {
    for operation in invalid_operations() {
        let mut session = FilenameDialogSession::default();
        let tree = workspace();
        session
            .apply_input_frame(&[query("a")], REVISION, Some(&tree))
            .map_err(|error| format!("{error:?}"))?;
        let expected = expected_error(&operation);
        let events = [query("changed"), include("["), event(operation)];
        assert_eq!(
            session.apply_input_frame(&events, REVISION, Some(&tree)),
            Err(expected)
        );
        assert_unchanged(&session);
        assert_eq!(
            session
                .apply_input_frame(&[], REVISION, Some(&tree))
                .map_err(|error| format!("{error:?}"))?,
            FilenameSearchOutcome::Unchanged
        );
    }
    Ok(())
}

#[test]
fn stale_or_future_event_rejects_the_whole_frame_before_mutation() -> Result<(), String> {
    for revision in [REVISION - 1, REVISION + 1] {
        let mut session = FilenameDialogSession::default();
        let tree = workspace();
        session
            .apply_input_frame(&[query("a")], REVISION, Some(&tree))
            .map_err(|error| format!("{error:?}"))?;
        let mut invalid = option(b"match-case", true);
        invalid.revision = revision;
        let expected = FilenameDialogInputError::StaleRevision {
            expected: REVISION,
            received: revision,
        };
        assert_eq!(
            session.apply_input_frame(&[query("changed"), invalid], REVISION, Some(&tree)),
            Err(expected)
        );
        assert_unchanged(&session);
    }
    Ok(())
}
