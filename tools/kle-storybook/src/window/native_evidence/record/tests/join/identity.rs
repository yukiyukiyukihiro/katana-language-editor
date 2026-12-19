use super::{ATTEMPT, OsString, Path, REVISION, RUN, TestResult, Value, write_json};

const RUN_FIELDS: usize = 3;

pub(super) fn reject_mismatched_expected_run(
    directory: &Path,
    index: &Path,
    data: &Value,
) -> TestResult {
    const DIFFERENT_REVISION: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    for expected in [
        [DIFFERENT_REVISION, RUN, ATTEMPT],
        [REVISION, "3", ATTEMPT],
        [REVISION, RUN, "2"],
    ] {
        let error = verify_run(directory, index, data, expected)
            .err()
            .ok_or("a valid and complete matrix from another execution must fail")?;
        assert_eq!(
            error.to_string(),
            "trusted index does not match the expected run identity"
        );
    }
    Ok(())
}

pub(super) fn verify_run(
    directory: &Path,
    index: &Path,
    data: &Value,
    expected: [&str; RUN_FIELDS],
) -> TestResult {
    let digest = write_json(index, data)?;
    let args = [
        directory.as_os_str().into(),
        index.as_os_str().into(),
        OsString::from(digest),
    ];
    crate::native_ime_join::NativeImeJoin::verify(
        args.into_iter().chain(expected.map(OsString::from)),
    )
}
