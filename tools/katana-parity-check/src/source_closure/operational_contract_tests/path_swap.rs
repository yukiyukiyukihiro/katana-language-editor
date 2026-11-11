use std::path::{Path, PathBuf};

use super::fixture::StagingFixture;
use super::{
    SourceClosureInput, SourceClosureInputLoaderVerifier, alternative_seed_input, fs,
    staging_fixture, validate_validation_receipt, write_materialized_source_closure,
    write_validation_receipt,
};
use crate::source_closure::{
    operational_loader::VerifiedSourceClosureInput,
    operational_publication::{
        publish_noncanonical_transaction_for_test,
        publish_noncanonical_transaction_with_check_for_test,
    },
    operational_publication_fingerprint::evidence_tree_fingerprint_for,
};

#[test]
fn fixed_verified_input_survives_path_swap_and_rejects_new_saved_b_before_rename()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = staging_fixture("fixed-input-new")?;
    let verified_a = SourceClosureInputLoaderVerifier::load(&fixture.input)?;
    let compared_a = fs::read(&fixture.input)?;
    assert_eq!(compared_a, verified_a.input().canonical_json_bytes()?);
    write_materialized_source_closure(&fixture.staging)?;
    let (b, _) = stage_alternative_input(&fixture, &verified_a, Some(&compared_a))?;
    validate_validation_receipt(&fixture.staging, &fixture.input)?;
    let output = fixture.root.join("private-new");
    let mut visited = false;
    let result = publish_noncanonical_transaction_with_check_for_test(
        &fixture.staging,
        &fixture.input,
        &verified_a,
        &output,
        |temporary| {
            visited = true;
            swap_temporary_input(temporary, verified_a.input(), &b)
        },
    );
    assert_private_transaction_rolled_back(visited, result, &output)?;
    assert_eq!(fs::read(&fixture.input)?, b.canonical_json_bytes()?);
    fs::remove_dir_all(fixture.root)?;
    Ok(())
}

#[test]
fn fixed_verified_input_rejects_coherent_existing_b_after_path_swap_without_changes()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = staging_fixture("fixed-input-existing")?;
    let verified_a = SourceClosureInputLoaderVerifier::load(&fixture.input)?;
    assert_eq!(
        fs::read(&fixture.input)?,
        verified_a.input().canonical_json_bytes()?
    );
    let (b, verified_b) = stage_alternative_input(&fixture, &verified_a, None)?;
    write_materialized_source_closure(&fixture.staging)?;
    let output = fixture.root.join("private-existing");
    let destination = publish_noncanonical_transaction_for_test(
        &fixture.staging,
        &fixture.input,
        &verified_b,
        &output,
    )?;
    let loaded_b =
        SourceClosureInputLoaderVerifier::load(&destination.join("source-closure-input.json"))?;
    assert_eq!(loaded_b.input().katana_seed_paths, b.katana_seed_paths);
    assert_existing_output_preserved(&fixture, &verified_a, &output, &destination)?;
    assert_eq!(fs::read(&fixture.input)?, b.canonical_json_bytes()?);
    fs::remove_dir_all(fixture.root)?;
    Ok(())
}

fn stage_alternative_input(
    fixture: &StagingFixture,
    verified_a: &VerifiedSourceClosureInput,
    compared_a: Option<&[u8]>,
) -> Result<(SourceClosureInput, VerifiedSourceClosureInput), Box<dyn std::error::Error>> {
    let b = alternative_seed_input(verified_a.input())?;
    if let Some(compared_a) = compared_a {
        assert_ne!(compared_a, b.canonical_json_bytes()?);
    }
    fs::write(&fixture.input, b.canonical_json_bytes()?)?;
    let verified_b = SourceClosureInputLoaderVerifier::load(&fixture.input)?;
    assert_ne!(
        verified_a.identity_fingerprint(),
        verified_b.identity_fingerprint()
    );
    write_validation_receipt(&fixture.staging, &fixture.input, &verified_b)?;
    Ok((b, verified_b))
}

fn swap_temporary_input(
    temporary: &Path,
    expected: &SourceClosureInput,
    b: &SourceClosureInput,
) -> Result<(), String> {
    let path = temporary.join("source-closure-input.json");
    let saved_a = SourceClosureInputLoaderVerifier::load(&path)?;
    assert_eq!(
        saved_a.input().katana_seed_paths,
        expected.katana_seed_paths
    );
    assert_ne!(saved_a.input().katana_seed_paths, b.katana_seed_paths);
    let mut saved_b = saved_a.input().clone();
    saved_b.katana_seed_paths = b.katana_seed_paths.clone();
    fs::write(&path, saved_b.canonical_json_bytes()?).map_err(|e| e.to_string())?;
    let coherent_b = SourceClosureInputLoaderVerifier::load(&path)?;
    assert_eq!(
        coherent_b.input().canonical_json_bytes()?,
        saved_b.canonical_json_bytes()?
    );
    Ok(())
}

fn assert_private_transaction_rolled_back(
    visited: bool,
    result: Result<PathBuf, String>,
    output: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    assert!(visited);
    assert!(
        matches!(result, Err(error) if error == "relocated publication input differs from fixed verified candidate")
    );
    let parent = output.join("v0-1-0/source-closure-input");
    assert_eq!(
        fs::read_dir(&parent)?.count(),
        0,
        "failed private transaction must roll back"
    );
    Ok(())
}

fn assert_existing_output_preserved(
    fixture: &StagingFixture,
    verified_a: &VerifiedSourceClosureInput,
    output: &Path,
    destination: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let before = evidence_tree_fingerprint_for(destination)?;
    let result = publish_noncanonical_transaction_for_test(
        &fixture.staging,
        &fixture.input,
        verified_a,
        output,
    );
    assert!(
        matches!(result, Err(error) if error == "relocated publication input differs from fixed verified candidate")
    );
    assert_eq!(before, evidence_tree_fingerprint_for(destination)?);
    Ok(())
}
