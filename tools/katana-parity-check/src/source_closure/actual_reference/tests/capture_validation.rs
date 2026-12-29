use super::super::actual_reference_test_support::rewrite_input;
use super::super::operational_fixture::fixture;
use super::super::operational_test_support::{cleanup_dir, string_result};
use crate::source_closure::{
    actual_reference::ActualReferenceVerifier, operational_input::KatanaTreeEvidence,
    operational_loader::SourceClosureInputLoaderVerifier,
};

#[test]
fn loader_rejects_duplicate_and_missing_seed_tree_capture() -> Result<(), Box<dyn std::error::Error>>
{
    assert_duplicate_tree_capture_rejected()?;
    assert_missing_seed_capture_rejected()
}

fn assert_duplicate_tree_capture_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("sdk-capture-duplicate")?;
    let mut input = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?
        .input()
        .clone();
    input
        .root
        .evidence
        .katana_tree
        .push(input.root.evidence.katana_tree[0].clone());
    input.root.katana_tree_fingerprint =
        KatanaTreeEvidence::set_fingerprint(&input.root.evidence.katana_tree);
    rewrite_input(&fixture.input_json, &input)?;
    let error = SourceClosureInputLoaderVerifier::load(&fixture.input_json)
        .err()
        .ok_or("loader accepted duplicate tree paths")?;
    assert!(
        error.contains("duplicate KatanA tree source path"),
        "{error}"
    );
    cleanup_dir(fixture.root)?;
    Ok(())
}

fn assert_missing_seed_capture_rejected() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("sdk-capture-missing-seed")?;
    let mut input = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?
        .input()
        .clone();
    let seed = input.katana_seed_paths[0].clone();
    input
        .root
        .evidence
        .katana_tree
        .retain(|entry| entry.source_path != seed);
    input.root.katana_tree_fingerprint =
        KatanaTreeEvidence::set_fingerprint(&input.root.evidence.katana_tree);
    rewrite_input(&fixture.input_json, &input)?;
    let error = SourceClosureInputLoaderVerifier::load(&fixture.input_json)
        .err()
        .ok_or("loader accepted a seed absent from the captured tree")?;
    assert!(
        error.contains("source tree does not match the assembled KatanA provenance"),
        "{error}"
    );
    cleanup_dir(fixture.root)?;
    Ok(())
}

#[test]
fn bind_propagates_missing_sdk_object_failure() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("sdk-missing-objects")?;
    let verified = string_result(SourceClosureInputLoaderVerifier::load(&fixture.input_json))?;
    let owned_root =
        crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder::root()
            .map_err(super::super::operational_test_support::test_error)?;
    let checkout = owned_root.path().join("katana");
    crate::source_closure::fixed_reference::create_test_fixed_reference_checkout(&checkout)
        .map_err(super::super::operational_test_support::test_error)?;
    string_result(ActualReferenceVerifier::bind(&verified, &checkout))?;
    let pack_dir = checkout.join(".git/objects/pack");
    let backup = owned_root.path().join("objects-pack-backup");
    std::fs::rename(&pack_dir, &backup)?;
    std::fs::create_dir(&pack_dir)?;
    let result = ActualReferenceVerifier::bind(&verified, &checkout);
    cleanup_dir(fixture.root)?;
    let error = result
        .err()
        .ok_or("bind accepted a checkout with missing packed objects")?;
    assert!(error.contains("read object header"), "{error}");
    Ok(())
}
