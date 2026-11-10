use super::{TestResult, assert_io, with_directory, with_fs, write};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[test]
fn closes_directory_after_success() -> TestResult {
    let path = with_fs(|root| {
        write(root, "document.md", b"content")?;
        Ok(root.to_path_buf())
    })?;
    assert!(!path.try_exists()?);
    Ok(())
}

#[test]
fn closes_directory_after_real_operation_io_error() -> TestResult {
    let mut path = PathBuf::new();
    let mut expected = None;
    let result: TestResult = with_fs(|root| {
        path = root.to_path_buf();
        write(root, "document.md", b"content")?;
        expected = fs::read(root.join("missing.md")).err();
        fs::read(root.join("missing.md"))?;
        Err("missing read unexpectedly succeeded".into())
    });
    assert!(!path.try_exists()?);
    let actual = result.err().ok_or("operation error lost")?;
    let actual = actual
        .downcast_ref::<io::Error>()
        .ok_or("not an I/O error")?;
    assert_io(
        actual,
        &expected.ok_or("missing read unexpectedly succeeded")?,
    );
    Ok(())
}

#[test]
fn reports_real_close_io_error_after_successful_operation() -> TestResult {
    with_fs(|root| {
        let directory = tempfile::tempdir_in(root)?;
        let path = directory.path().to_path_buf();
        let mut expected = None;
        let result: TestResult = with_directory(directory, |path| {
            expected = Some(replace_directory_with_file(path)?);
            Ok(())
        });
        fs::remove_file(&path)?;
        let actual = result.err().ok_or("close error lost")?;
        let actual = actual
            .downcast_ref::<io::Error>()
            .ok_or("not an I/O error")?;
        let expected = expected.ok_or("close error not observed")?;
        assert_eq!(actual.kind(), expected.kind());
        assert!(actual.to_string().contains(&expected.to_string()));
        assert!(actual.to_string().contains(&format!("{path:?}")));
        Ok(())
    })
}

#[test]
fn combines_real_operation_and_close_errors_without_losing_either_message() -> TestResult {
    with_fs(|root| {
        let directory = tempfile::tempdir_in(root)?;
        let path = directory.path().to_path_buf();
        let mut expected = None;
        let result: TestResult = with_directory(directory, |path| {
            let close = replace_directory_with_file(path)?;
            let operation = fs::read(path.join("missing.md"))
                .err()
                .ok_or("read succeeded")?;
            expected = Some((operation.to_string(), close.to_string()));
            Err(operation.into())
        });
        fs::remove_file(&path)?;
        let message = result.err().ok_or("combined error lost")?.to_string();
        let (operation, close) = expected.ok_or("errors not observed")?;
        assert!(message.starts_with(&format!(
            "operation failed: {operation}; tempdir close failed: "
        )));
        assert!(message.contains(&close));
        assert!(message.contains(&format!("{path:?}")));
        Ok(())
    })
}

fn replace_directory_with_file(path: &Path) -> io::Result<io::Error> {
    fs::remove_dir(path)?;
    fs::write(path, b"cleanup obstruction")?;
    fs::remove_dir_all(path)
        .err()
        .ok_or_else(|| io::Error::other("remove_dir_all unexpectedly succeeded on a file"))
}
