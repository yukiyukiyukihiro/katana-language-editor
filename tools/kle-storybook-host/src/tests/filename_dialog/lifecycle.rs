use super::{FilenameDialogSession, FilenameEntry, FilenameSearchOutcome, FilenameWorkspace};
use super::{REVISION, exclude, include, option, paths, query};
use std::path::PathBuf;

type Diagnostics = (bool, Vec<String>, Vec<String>);

fn workspace(names: &[&str]) -> FilenameWorkspace {
    FilenameWorkspace {
        root: PathBuf::from("workspace"),
        tree: names
            .iter()
            .map(|name| FilenameEntry::File(PathBuf::from("workspace").join(name)))
            .collect(),
    }
}

fn diagnostics(session: &FilenameDialogSession) -> Diagnostics {
    (
        session.search().plan().query_error().is_some(),
        session
            .search()
            .plan()
            .include_issues()
            .iter()
            .map(|issue| issue.pattern().to_owned())
            .collect(),
        session
            .search()
            .plan()
            .exclude_issues()
            .iter()
            .map(|issue| issue.pattern().to_owned())
            .collect(),
    )
}

fn assert_diagnostics(session: &FilenameDialogSession, expected: &Diagnostics) {
    assert_eq!(diagnostics(session), *expected);
}

fn assert_inputs_and_diagnostics_preserved(
    session: &FilenameDialogSession,
    expected: &Diagnostics,
) {
    assert!(session.search().results().is_empty());
    assert_eq!(session.query(), "[");
    assert_eq!(session.include(), "[");
    assert_eq!(session.exclude(), "(");
    assert!(session.options().regex);
    assert!(session.options().case_sensitive);
    assert!(!session.options().whole_word);
    assert_diagnostics(session, expected);
}

fn assert_replacement_uses_stale_cache(
    session: &mut FilenameDialogSession,
    replacement: &FilenameWorkspace,
) -> Result<(), String> {
    assert_eq!(
        session
            .apply_input_frame(&[], REVISION, Some(replacement))
            .map_err(|error| format!("{error:?}"))?,
        FilenameSearchOutcome::Unchanged
    );
    assert_eq!(session.search().results(), paths(&["old.rs", "old.md"]));
    Ok(())
}

fn assert_recomputed_replacement(
    session: &mut FilenameDialogSession,
    replacement: &FilenameWorkspace,
) -> Result<(), String> {
    assert_eq!(
        session
            .apply_input_frame(&[], REVISION, Some(replacement))
            .map_err(|error| format!("{error:?}"))?,
        FilenameSearchOutcome::Recomputed
    );
    assert_eq!(
        session.search().results(),
        ["new.rs", "new.md"].map(|name| PathBuf::from("workspace").join(name))
    );
    Ok(())
}

#[test]
fn workspace_clear_preserves_dialog_inputs_and_diagnostics_then_recomputes() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    let original = workspace(&["old.rs", "old.md"]);
    let replacement = workspace(&["new.rs", "new.md"]);
    let inputs = [
        query("["),
        include("["),
        exclude("("),
        option(b"use-regex", true),
        option(b"match-case", true),
    ];
    session
        .apply_input_frame(&inputs, REVISION, Some(&original))
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(
        session
            .apply_input_frame(&[], REVISION, Some(&original))
            .map_err(|error| format!("{error:?}"))?,
        FilenameSearchOutcome::Unchanged
    );
    assert_eq!(session.search().results(), paths(&["old.rs", "old.md"]));
    let expected = diagnostics(&session);
    assert_eq!(expected, (true, vec!["[".to_owned()], vec!["(".to_owned()]));

    assert_replacement_uses_stale_cache(&mut session, &replacement)?;
    session.clear_workspace_results();
    assert_inputs_and_diagnostics_preserved(&session, &expected);
    assert_recomputed_replacement(&mut session, &replacement)
}
