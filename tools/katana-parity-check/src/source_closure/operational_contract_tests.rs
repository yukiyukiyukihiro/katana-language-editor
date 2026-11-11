use std::fs;

use self::fixture::{
    alternative_seed_input, staging_fixture, unique_root, write_materialized_source_closure,
};
use super::super::operational_input::{ProfileProbeInput, SourceClosureInput};
use super::super::operational_loader::SourceClosureInputLoaderVerifier;
use super::super::operational_publication::publish;
use super::super::operational_staging::{validate_validation_receipt, write_validation_receipt};
use super::super::operational_staging_layout::validate_profile_layout;

#[path = "operational_contract_tests/fixture.rs"]
mod fixture;

#[test]
fn unknown_profile_artifact_directory_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = staging_fixture("unknown-profile")?;
    fs::create_dir(fixture.staging.join("profiles/unknown"))?;
    let result = validate_profile_layout(&fixture.staging, "run-1");
    fs::remove_dir_all(fixture.root)?;
    assert!(result.is_err());
    Ok(())
}

#[test]
fn cross_run_profile_evidence_is_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = staging_fixture("cross-run")?;
    let profile = fixture.staging.join("profiles/macos-latest/probe.json");
    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&profile)?)?;
    value["rustc_vv_raw"]["capture_id"] = serde_json::json!("run::other::profile::macos");
    let input: ProfileProbeInput = serde_json::from_value(value)?;
    fs::remove_file(&profile)?;
    super::super::operational_output::write_canonical_json(&profile, &input)?;
    let result = validate_profile_layout(&fixture.staging, "run-1");
    fs::remove_dir_all(fixture.root)?;
    assert!(result.is_err());
    Ok(())
}

#[test]
fn publication_requires_validation_receipt() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = staging_fixture("before-validation")?;
    let verified = SourceClosureInputLoaderVerifier::load(&fixture.input)?;
    let result = publish(
        &fixture.staging,
        &fixture.input,
        &verified,
        &unique_root("before-validation")?,
    );
    fs::remove_dir_all(fixture.root)?;
    assert!(matches!(result, Err(message) if message.contains("validation receipt")));
    Ok(())
}

#[test]
fn publication_requires_materialized_source_closure_artifact()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = staging_fixture("missing-materialized")?;
    let verified = SourceClosureInputLoaderVerifier::load(&fixture.input)?;
    write_validation_receipt(&fixture.staging, &fixture.input, &verified)?;
    let result = publish(
        &fixture.staging,
        &fixture.input,
        &verified,
        &unique_root("missing-materialized")?,
    );
    fs::remove_dir_all(fixture.root)?;
    assert!(matches!(
        result,
        Err(message) if message.contains("materialized source-closure artifact is required")
    ));
    Ok(())
}

#[test]
fn atomic_publish_and_existing_mismatch_are_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = staging_fixture("atomic")?;
    let verified = SourceClosureInputLoaderVerifier::load(&fixture.input)?;
    write_validation_receipt(&fixture.staging, &fixture.input, &verified)?;
    write_materialized_source_closure(&fixture.staging)?;
    validate_validation_receipt(&fixture.staging, &fixture.input)?;
    let canonical_root = unique_root("atomic")?;
    assert_dummy_publish_rejected(&fixture, &verified, &canonical_root);
    let published =
        super::super::operational_publication::publish_noncanonical_transaction_for_test(
            &fixture.staging,
            &fixture.input,
            &verified,
            &canonical_root,
        )?;
    assert_published_paths(&published, &canonical_root);
    change_published_timestamp(&published)?;
    let result = super::super::operational_publication::publish_noncanonical_transaction_for_test(
        &fixture.staging,
        &fixture.input,
        &verified,
        &canonical_root,
    );
    fs::remove_dir_all(fixture.root)?;
    fs::remove_dir_all(canonical_root)?;
    assert!(result.is_err());
    Ok(())
}

fn assert_dummy_publish_rejected(
    fixture: &fixture::StagingFixture,
    verified: &super::super::operational_loader::VerifiedSourceClosureInput,
    canonical_root: &std::path::Path,
) {
    let denied = publish(&fixture.staging, &fixture.input, verified, canonical_root);
    assert!(
        denied.is_err(),
        "dummy bytes must never pass canonical wrapper"
    );
    assert!(!canonical_root.exists());
}

#[test]
fn new_and_existing_canonical_roots_reject_same_open_semantics_without_output_changes()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
    let context = semantic::ValidationContext::new()?;
    let open = semantic::tests::OpenFixture::load(&context)?;
    open.validated(&context)?;
    let fixture = staging_fixture("semantic-open")?;
    let verified = SourceClosureInputLoaderVerifier::load(&fixture.input)?;
    write_validation_receipt(&fixture.staging, &fixture.input, &verified)?;
    stage_open_materialized(&fixture.staging, &open)?;
    let canonical_root = unique_root("semantic-open")?;
    let result = publish(&fixture.staging, &fixture.input, &verified, &canonical_root);
    assert!(matches!(result, Err(e) if e.contains("reviewed_selection_absent")));
    assert!(!canonical_root.exists());
    let destination =
        super::super::operational_publication::publish_noncanonical_transaction_for_test(
            &fixture.staging,
            &fixture.input,
            &verified,
            &canonical_root,
        )?;
    assert_existing_open_output_preserved(&fixture, &verified, &canonical_root, &destination)?;
    fs::remove_dir_all(fixture.root)?;
    fs::remove_dir_all(canonical_root)?;
    Ok(())
}

fn assert_published_paths(published: &std::path::Path, canonical_root: &std::path::Path) {
    assert_eq!(
        published,
        canonical_root.join(format!(
            "v0-1-0/source-closure-input/{}",
            crate::source_closure::operational_input::FIXED_KATANA_REVISION
        ))
    );
    assert!(published.join("source-closure-input.json").is_file());
    assert!(published.join("artifacts/source-closure.json").is_file());
    assert!(!published.join(".tmp").exists());
}

fn change_published_timestamp(
    published: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut value: serde_json::Value =
        serde_json::from_slice(&fs::read(published.join("source-closure-input.json"))?)?;
    value["root"]["generated_at_utc"] = serde_json::json!("2026-08-22T00:00:00Z");
    let changed: SourceClosureInput = serde_json::from_value(value)?;
    fs::write(
        published.join("source-closure-input.json"),
        changed.canonical_json_bytes()?,
    )?;
    Ok(())
}

fn stage_open_materialized(
    staging: &std::path::Path,
    open: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture,
) -> Result<(), Box<dyn std::error::Error>> {
    let directory = staging.join("materialized");
    fs::create_dir(&directory)?;
    fs::write(directory.join("source-closure.json"), &open.source_bytes)?;
    super::super::operational_output::write_canonical_json(
        &directory.join("branch-catalog.json"),
        &open.branches,
    )?;
    super::super::operational_output::write_canonical_json(
        &directory.join("leaf-manifest.json"),
        &open.manifest()?,
    )?;
    Ok(())
}

fn assert_existing_open_output_preserved(
    fixture: &fixture::StagingFixture,
    verified: &super::super::operational_loader::VerifiedSourceClosureInput,
    canonical_root: &std::path::Path,
    destination: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let before = super::super::operational_publication_fingerprint::evidence_tree_fingerprint_for(
        destination,
    )?;
    let result = publish(&fixture.staging, &fixture.input, verified, canonical_root);
    assert!(matches!(result, Err(e) if e.contains("reviewed_selection_absent")));
    assert_eq!(
        before,
        super::super::operational_publication_fingerprint::evidence_tree_fingerprint_for(
            destination
        )?
    );
    Ok(())
}

#[path = "operational_contract_tests/path_swap.rs"]
mod path_swap;
