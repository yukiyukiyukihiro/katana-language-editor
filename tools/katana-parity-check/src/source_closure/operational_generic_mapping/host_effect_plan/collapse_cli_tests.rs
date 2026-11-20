use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::operational_lifecycle::run_cli;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn selector_cli_routes_all_four_source_options_to_real_plan_input_validation() -> TestResult {
    let root = FixtureBuilder::root()?;
    let missing = root.path().join("missing-manifest.json");
    let args = selector_args(missing.to_str().ok_or("input path is not UTF-8")?);
    let error = run_cli(&args)
        .err()
        .ok_or("missing source input was accepted")?;
    assert!(
        error.starts_with("failed to read leaf manifest:"),
        "{error}"
    );
    Ok(())
}

#[test]
fn selector_cli_rejects_invalid_profile_and_run_before_source_reads() -> TestResult {
    let mut args = selector_args("must-not-be-read");
    args[10] = "other".into();
    assert_eq!(
        run_cli(&args),
        Err("unsupported host effect plan profile: other".into())
    );
    args[10] = "macos-latest".into();
    args[12] = "invalid run".into();
    assert_eq!(
        run_cli(&args),
        Err("host effect plan run-id must be nonempty and contain no whitespace".into())
    );
    Ok(())
}

fn selector_args(input: &str) -> Vec<String> {
    [
        "select-host-effect-collapse",
        "--input",
        input,
        "--source-closure",
        input,
        "--branches",
        input,
        "--mapping",
        input,
        "--profile-id",
        "macos-latest",
        "--run-id",
        "42",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}
