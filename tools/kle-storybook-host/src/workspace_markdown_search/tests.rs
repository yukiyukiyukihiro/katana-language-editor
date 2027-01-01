use super::{
    WorkspaceMarkdownSearchInput as Input, WorkspaceMarkdownSearchOutcome as Outcome,
    WorkspaceMarkdownSearchState as State, WorkspaceMarkdownSearchTrigger as Trigger,
};
use crate::{WorkspaceContentOptions as Options, WorkspaceSearchSnapshot as Snapshot};
use std::{error::Error, fs, io, path::Path};

mod cache;
mod disk;
mod fixture;
mod history;
mod lifecycle;
mod matching;
mod triggers;
mod validation;

use fixture::Fixture;
type TestResult<T = ()> = Result<T, Box<dyn Error>>;

fn with_fs<T>(operation: impl FnOnce(&Fixture<'_>) -> TestResult<T>) -> TestResult<T> {
    let directory = tempfile::tempdir()?;
    let root = directory.path().to_path_buf();
    let result = operation(&Fixture::new(&root));
    let closed = directory.close();
    match (result, closed) {
        (result, Ok(())) => {
            assert!(matches!(fs::metadata(root), Err(error)
                if error.kind() == io::ErrorKind::NotFound));
            result
        }
        (Ok(_), Err(error)) => Err(error.into()),
        (Err(operation), Err(close)) => {
            Err(format!("operation failed: {operation}; tempdir close failed: {close}").into())
        }
    }
}

fn input<'a>(query: &'a str, workspace: &'a Snapshot) -> Input<'a> {
    Input {
        query,
        options: Options::new(),
        workspace: Some(workspace),
    }
}

fn search(state: &mut State, workspace: &Snapshot, query: &str) -> TestResult<Outcome> {
    Ok(state.update(input(query, workspace), Trigger::Passive)?)
}

fn assert_hit(state: &State, path: &Path, line: usize, range: std::ops::Range<usize>, text: &str) {
    let hits: Vec<_> = state
        .report()
        .hits
        .iter()
        .map(|hit| {
            (
                hit.path.as_path(),
                hit.line_index,
                hit.byte_range.clone(),
                hit.snippet.as_str(),
            )
        })
        .collect();
    assert_eq!(hits, vec![(path, line, range, text)]);
}

#[test]
fn cleanup_runs_after_an_actual_filesystem_operation_error() {
    let mut root_path = std::path::PathBuf::new();
    let result: TestResult = with_fs(|fixture| {
        root_path = fixture.root().to_path_buf();
        let path = fixture.write("nested/doc.md", b"preserved bytes")?;
        assert_eq!(fs::read(path)?, b"preserved bytes");
        fs::read(fixture.root().join("absent.md"))?;
        Ok(())
    });
    assert!(matches!(result, Err(ref error)
        if error.downcast_ref::<io::Error>().is_some_and(|error|
            error.kind() == io::ErrorKind::NotFound && error.raw_os_error().is_some())));
    assert!(matches!(fs::metadata(root_path), Err(error)
        if error.kind() == io::ErrorKind::NotFound));
}
