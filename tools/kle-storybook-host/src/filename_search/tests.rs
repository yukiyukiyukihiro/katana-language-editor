use super::{
    FilenameEntry, FilenameFilterSnapshot, FilenameSearchInput, FilenameSearchOutcome,
    FilenameSearchState, FilenameWorkspace,
};
use katana_language_editor::search::filename::FilenameOptions;
use std::path::PathBuf;

mod cache;
mod diagnostics;
mod generations;
mod lifecycle;
mod matching;
mod paths;
mod traversal;
mod workspace;

fn path(relative: &str) -> PathBuf {
    PathBuf::from("workspace").join(relative)
}

fn file(relative: &str) -> FilenameEntry {
    FilenameEntry::File(path(relative))
}

fn paths(relative: &[&str]) -> Vec<PathBuf> {
    relative.iter().map(|relative| path(relative)).collect()
}

fn workspace(relative: &[&str]) -> FilenameWorkspace {
    FilenameWorkspace {
        root: PathBuf::from("workspace"),
        tree: relative.iter().map(|relative| file(relative)).collect(),
    }
}

fn search_input(
    state: &mut FilenameSearchState,
    workspace: Option<&FilenameWorkspace>,
    before: (&str, &str),
    after: (&str, &str, &str),
    options: FilenameOptions,
) -> FilenameSearchOutcome {
    state.update(
        FilenameFilterSnapshot::compile(before.0, before.1),
        FilenameSearchInput {
            query: after.0,
            include: after.1,
            exclude: after.2,
            options,
            workspace,
        },
    )
}

fn steady(
    state: &mut FilenameSearchState,
    workspace: Option<&FilenameWorkspace>,
    query: &str,
    include: &str,
    exclude: &str,
) -> FilenameSearchOutcome {
    search_input(
        state,
        workspace,
        (include, exclude),
        (query, include, exclude),
        FilenameOptions::new(),
    )
}

fn assert_paths(state: &FilenameSearchState, expected: &[&str]) {
    assert_eq!(state.results(), paths(expected));
}
