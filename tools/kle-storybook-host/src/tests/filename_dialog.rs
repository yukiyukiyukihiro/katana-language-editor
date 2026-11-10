use crate::{FilenameDialogSession, FilenameEntry, FilenameSearchOutcome, FilenameWorkspace};
use katana_ui_core::egui::text_command_surface::{
    KucDialogTarget, SelectionDialogEvent, SelectionDialogOperation,
};
use std::path::PathBuf;

mod lifecycle;
mod rejected;
mod submission;
const REVISION: u64 = 19;

fn mode() -> KucDialogTarget {
    KucDialogTarget::from_opaque_bytes(b"filename")
}

fn event(operation: SelectionDialogOperation) -> SelectionDialogEvent {
    SelectionDialogEvent {
        revision: REVISION,
        occurrence: 1,
        operation,
    }
}

fn query(value: &str) -> SelectionDialogEvent {
    event(SelectionDialogOperation::QueryChanged {
        mode: mode(),
        value: value.into(),
    })
}

fn include(value: &str) -> SelectionDialogEvent {
    event(SelectionDialogOperation::IncludeChanged {
        mode: mode(),
        value: value.into(),
    })
}

fn exclude(value: &str) -> SelectionDialogEvent {
    event(SelectionDialogOperation::ExcludeChanged {
        mode: mode(),
        value: value.into(),
    })
}

fn option(name: &[u8], selected: bool) -> SelectionDialogEvent {
    event(SelectionDialogOperation::OptionChanged {
        mode: mode(),
        option: KucDialogTarget::from_opaque_bytes(name),
        selected,
    })
}

fn workspace() -> FilenameWorkspace {
    FilenameWorkspace {
        root: PathBuf::from("workspace"),
        tree: ["a.rs", "a.md", "A.rs", "日本語⭐️.md"]
            .map(|name| FilenameEntry::File(PathBuf::from("workspace").join(name)))
            .into(),
    }
}

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names
        .iter()
        .map(|name| PathBuf::from("workspace").join(name))
        .collect()
}

fn apply(
    session: &mut FilenameDialogSession,
    events: &[SelectionDialogEvent],
    tree: &FilenameWorkspace,
) -> Result<FilenameSearchOutcome, String> {
    session
        .apply_input_frame(events, REVISION, Some(tree))
        .map_err(|error| format!("{error:?}"))
}

#[test]
fn query_and_case_option_use_the_existing_filename_engine() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    let tree = workspace();
    assert_eq!(
        session
            .apply_input_frame(&[query("a")], REVISION, Some(&tree))
            .map_err(|error| format!("{error:?}"))?,
        FilenameSearchOutcome::Recomputed
    );
    assert_eq!(session.search().results(), paths(&["a.rs", "a.md", "A.rs"]));
    session
        .apply_input_frame(&[option(b"match-case", true)], REVISION, Some(&tree))
        .map_err(|error| format!("{error:?}"))?;
    assert!(session.options().case_sensitive);
    assert_eq!(session.search().results(), paths(&["a.rs", "a.md"]));
    Ok(())
}

#[test]
fn filter_input_uses_the_pre_input_snapshot_and_post_input_cache_key() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    let tree = workspace();
    let first = session
        .apply_input_frame(&[include(r"\.rs$")], REVISION, Some(&tree))
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(first, FilenameSearchOutcome::Cleared);
    let next = session
        .apply_input_frame(&[], REVISION, Some(&tree))
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(next, FilenameSearchOutcome::Unchanged);
    assert!(session.search().results().is_empty());
    session
        .apply_input_frame(&[query("a")], REVISION, Some(&tree))
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(session.search().results(), paths(&["a.rs", "A.rs"]));
    Ok(())
}

#[test]
fn invalid_regex_keeps_typed_diagnostics_and_original_filter_behavior() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    let tree = workspace();
    session
        .apply_input_frame(&[include(r"\.md$, [")], REVISION, Some(&tree))
        .map_err(|error| format!("{error:?}"))?;
    let events = [query("["), option(b"use-regex", true)];
    session
        .apply_input_frame(&events, REVISION, Some(&tree))
        .map_err(|error| format!("{error:?}"))?;
    assert!(session.search().plan().query_error().is_some());
    assert_eq!(session.search().plan().include_issues().len(), 1);
    assert_eq!(session.search().results(), paths(&["a.md", "日本語⭐️.md"]));
    Ok(())
}

#[test]
fn unicode_query_preserves_the_exact_vs16_sequence() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    session
        .apply_input_frame(&[query("⭐️")], REVISION, Some(&workspace()))
        .map_err(|error| format!("{error:?}"))?;
    assert_eq!(session.query(), "\u{2b50}\u{fe0f}");
    assert_eq!(session.search().results(), paths(&["日本語⭐️.md"]));
    Ok(())
}

#[test]
fn whole_word_and_exclude_are_not_confused_with_the_other_options() -> Result<(), String> {
    let mut session = FilenameDialogSession::default();
    let tree = workspace();
    apply(&mut session, &[query("r")], &tree)?;
    assert_eq!(session.search().results(), paths(&["a.rs", "A.rs"]));
    apply(&mut session, &[option(b"match-word", true)], &tree)?;
    assert!(session.options().whole_word);
    assert!(session.search().results().is_empty());
    apply(&mut session, &[exclude(r"\.rs$")], &tree)?;
    apply(
        &mut session,
        &[query("a"), option(b"match-word", false)],
        &tree,
    )?;
    assert_eq!(session.search().results(), paths(&["a.md"]));
    Ok(())
}
