use super::WorkspaceContentSearchReport;
use std::{
    error::Error,
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
};

#[path = "tests/candidates.rs"]
mod candidates;
#[path = "tests/disk_state.rs"]
mod disk_state;
#[path = "tests/failures.rs"]
mod failures;
#[path = "tests/limits.rs"]
mod limits;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;
type HitRow<'a> = (&'a Path, usize, Range<usize>, &'a str);

fn with_temp_fs<T>(operation: impl FnOnce(&Path) -> TestResult<T>) -> TestResult<T> {
    let directory = tempfile::tempdir()?;
    let result = operation(directory.path());
    let closed = directory.close();
    match (result, closed) {
        (result, Ok(())) => result,
        (Ok(_), Err(error)) => Err(error.into()),
        (Err(operation), Err(close)) => {
            Err(format!("operation failed: {operation}; tempdir close failed: {close}").into())
        }
    }
}

fn write(root: &Path, relative: &str, bytes: &[u8]) -> io::Result<PathBuf> {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, bytes)?;
    Ok(path)
}

fn hit_rows(report: &WorkspaceContentSearchReport) -> Vec<HitRow<'_>> {
    report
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
        .collect()
}

#[test]
fn closes_temp_directory_even_when_operation_returns_error() {
    let mut directory_path = PathBuf::new();
    let result: TestResult = with_temp_fs(|root| {
        directory_path = root.to_path_buf();
        write(root, "nested/doc.md", b"content")?;
        Err(io::Error::new(io::ErrorKind::InvalidData, "operation failed").into())
    });
    assert!(matches!(result, Err(ref error)
        if error.downcast_ref::<io::Error>().map(io::Error::kind)
            == Some(io::ErrorKind::InvalidData)));
    assert!(matches!(fs::metadata(&directory_path), Err(error)
        if error.kind() == io::ErrorKind::NotFound));
}
