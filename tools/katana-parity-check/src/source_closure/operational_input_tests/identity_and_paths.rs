use super::super::operational_fixture::fixture;
use super::super::operational_test_support::{
    TestResult, cleanup_dir, mutate_input, option_result, reject,
};

#[test]
fn katana_tree_source_paths_reject_duplicate_traversal_and_non_rust() -> TestResult {
    let duplicate = fixture("tree-duplicate")?;
    mutate_input(&duplicate, |value| {
        value["root"]["evidence"]["katana_tree"][1]["source_path"] =
            value["root"]["evidence"]["katana_tree"][0]["source_path"].clone();
        Ok(())
    })?;
    reject(duplicate)?;
    for path in [
        "../foreign.rs",
        "/foreign.rs",
        "foreign\\source.rs",
        "foreign.txt",
    ] {
        let fixture = fixture("tree-invalid-path")?;
        mutate_input(&fixture, |value| {
            value["root"]["evidence"]["katana_tree"][0]["source_path"] = serde_json::json!(path);
            Ok(())
        })?;
        reject(fixture)?;
    }
    Ok(())
}

#[test]
fn timestamp_only_changes_preserve_identity() -> TestResult {
    let first = fixture("timestamp-first")?;
    let first_verified =
        crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier::load(
            &first.input_json,
        )
        .map_err(super::super::operational_test_support::test_error)?;
    let first_identity = first_verified.identity_fingerprint().to_string();
    cleanup_dir(first.root)?;
    let second = fixture("timestamp-second")?;
    mutate_input(&second, |value| {
        value["root"]["generated_at_utc"] = serde_json::json!("2026-08-21T12:34:56Z");
        Ok(())
    })?;
    let second_verified =
        crate::source_closure::operational_loader::SourceClosureInputLoaderVerifier::load(
            &second.input_json,
        )
        .map_err(super::super::operational_test_support::test_error)?;
    assert_eq!(first_identity, second_verified.identity_fingerprint());
    cleanup_dir(second.root)?;
    Ok(())
}

#[test]
fn unknown_fields_and_direct_unverified_materialization_path_reject() -> TestResult {
    let fixture = fixture("unknown-field")?;
    mutate_input(&fixture, |value| {
        value["root"]["unexpected"] = serde_json::json!(true);
        Ok(())
    })?;
    reject(fixture)?;
    let source = include_str!("../materializer.rs");
    assert!(source.contains("verified: &VerifiedSourceClosureInput"));
    assert!(!source.contains("input: &SourceClosureInput"));
    Ok(())
}

#[test]
fn mixed_capture_runs_reject() -> TestResult {
    let fixture = fixture("mixed-run")?;
    mutate_input(&fixture, |value| {
        value["profile_probes"][1]["rustc_vv_raw"]["capture_id"] =
            serde_json::json!("run::different-run::profile::windows::rustc-vv");
        Ok(())
    })?;
    reject(fixture)
}

#[test]
fn noncanonical_input_json_rejects_before_evidence_validation() -> TestResult {
    let fixture = fixture("noncanonical")?;
    let bytes = std::fs::read(&fixture.input_json)?;
    let truncated = option_result(
        bytes.get(..bytes.len().saturating_sub(1)),
        "input fixture is empty",
    )?;
    std::fs::write(&fixture.input_json, truncated)?;
    reject(fixture)
}
