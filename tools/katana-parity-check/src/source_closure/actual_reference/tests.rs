use super::actual_reference_test_support::{forge_captured_source, forge_captured_sources};
use super::operational_fixture::fixture;
use super::operational_test_support::{cleanup_dir, string_result, test_error};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::{
    actual_reference::ActualReferenceVerifier,
    fixed_reference::create_test_fixed_reference_checkout,
    operational_loader::SourceClosureInputLoaderVerifier,
};
use std::fs;

#[path = "tests/capture_validation.rs"]
mod capture_validation;

#[test]
fn sdk_bytes_drive_binding_and_reads_remain_fixed() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("sdk-source-binding")?;
    let verified = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?;
    let owned_root = FixtureBuilder::root().map_err(test_error)?;
    let checkout = owned_root.path().join("katana");
    create_test_fixed_reference_checkout(&checkout).map_err(test_error)?;
    let binding = string_result(ActualReferenceVerifier::bind(&verified, &checkout))?;

    let relative = verified.input().katana_seed_paths[0].clone();
    let independent_expected = fs::read(fixture.katana_root.join(&relative))?;
    let canonical_checkout = binding.katana_root();
    let expected = binding.read_source(&canonical_checkout.join(&relative))?;
    assert_eq!(expected, independent_expected);
    fs::write(checkout.join(&relative), b"edited worktree source\n")?;
    assert_eq!(
        binding.read_source(&canonical_checkout.join(&relative))?,
        expected
    );

    let uncaptured = canonical_checkout.join("crates/not-captured.rs");
    fs::write(&uncaptured, b"pub const UNCATURED: bool = true;\n")?;
    let error = binding
        .read_source(&uncaptured)
        .err()
        .ok_or("uncaptured source was accepted")?;
    assert!(error.contains("not captured in the KatanA tree"), "{error}");

    cleanup_dir(fixture.root)?;
    Ok(())
}
#[test]
fn loader_accepted_forged_capture_is_rejected_by_sdk_bytes()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("sdk-forged-capture")?;
    let original = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?;
    let owned_root = FixtureBuilder::root().map_err(test_error)?;
    let checkout = owned_root.path().join("katana");
    create_test_fixed_reference_checkout(&checkout).map_err(test_error)?;
    let initial_binding = string_result(ActualReferenceVerifier::bind(&original, &checkout))?;
    drop(initial_binding);

    let forged_bytes = "pub const FORGED_CAPTURE: &str = \"偽造⭐️\";\r\n".as_bytes();
    let forged = forge_captured_sources(&fixture.input_json, &checkout, forged_bytes)?;
    let result = ActualReferenceVerifier::bind(&forged, &checkout);
    cleanup_dir(fixture.root)?;
    let error = result
        .err()
        .ok_or("SDK-authenticated source accepted forged capture bytes")?;
    assert!(
        error.contains("KatanA tree capture differs from actual source"),
        "{error}"
    );

    Ok(())
}
#[test]
fn loader_accepted_single_non_seed_forgery_is_rejected_by_sdk_bytes()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("sdk-forged-non-seed-capture")?;
    let original = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?;
    let owned_root = FixtureBuilder::root().map_err(test_error)?;
    let checkout = owned_root.path().join("katana");
    create_test_fixed_reference_checkout(&checkout).map_err(test_error)?;
    let initial_binding = string_result(ActualReferenceVerifier::bind(&original, &checkout))?;
    drop(initial_binding);

    let seed = original.input().katana_seed_paths[0].as_str();
    let selected = non_seed_path(original.input(), seed)?;
    let seed_hash = captured_seed_hash(original.input(), seed)?;
    let seed_checkout_bytes = fs::read(checkout.join(seed))?;
    let forged_bytes = b"pub const FORGED_NON_SEED_CAPTURE: bool = true;\n";
    let forged = forge_captured_source(&fixture.input_json, &checkout, &selected, forged_bytes)?;
    assert_seed_capture_preserved(forged.input(), seed, &seed_hash, &selected)?;
    assert_eq!(fs::read(checkout.join(seed))?, seed_checkout_bytes);

    let result = ActualReferenceVerifier::bind(&forged, &checkout);
    cleanup_dir(fixture.root)?;
    let error = result
        .err()
        .ok_or("SDK-authenticated source accepted forged non-seed bytes")?;
    assert!(
        error.contains("KatanA tree capture differs from actual source"),
        "{error}"
    );
    assert!(error.contains(&selected), "{error}");
    Ok(())
}

fn non_seed_path(
    input: &crate::source_closure::operational_input::SourceClosureInput,
    seed: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    input
        .root
        .evidence
        .katana_tree
        .iter()
        .find(|entry| entry.source_path != seed)
        .map(|entry| entry.source_path.clone())
        .ok_or_else(|| "fixture has no non-seed KatanA tree path".into())
}

fn captured_seed_hash(
    input: &crate::source_closure::operational_input::SourceClosureInput,
    seed: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    input
        .root
        .evidence
        .katana_tree
        .iter()
        .find(|entry| entry.source_path == seed)
        .map(|entry| entry.evidence.sha256.clone())
        .ok_or_else(|| "fixture seed is absent from the KatanA tree".into())
}

fn assert_seed_capture_preserved(
    input: &crate::source_closure::operational_input::SourceClosureInput,
    seed: &str,
    expected_hash: &str,
    selected: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let retained_seed = input
        .root
        .evidence
        .katana_tree
        .iter()
        .find(|entry| entry.source_path == seed)
        .ok_or("forged input lost its original seed capture")?;
    assert_eq!(retained_seed.evidence.sha256, expected_hash);
    assert_ne!(selected, seed);
    Ok(())
}
