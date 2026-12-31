use super::{CandidateBinding, candidate_binding};
use crate::source_closure::{
    fingerprint::sha256_hex,
    fixed_reference::SdkSourceRoot,
    functional_frame_intake::{BulkCloseCase, bulk_close_candidate_input},
    requirement_diagnostic::reviewed_bulk_close_candidate,
    requirement_reference_catalog::semantic_membership::canonical,
};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

#[path = "tests/capture.rs"]
mod capture;
#[path = "tests/fixture_inputs.rs"]
mod fixture_inputs;

use fixture_inputs::FixtureInputs;

const CASES: [BulkCloseCase; 4] = [
    BulkCloseCase::Others,
    BulkCloseCase::All,
    BulkCloseCase::Right,
    BulkCloseCase::Left,
];

#[test]
fn bulk_close_fixed_candidates_bind_captured_storybook() -> Result<(), String> {
    let context = canonical::ValidationContext::new()?;
    let fixture = canonical::tests::OpenFixture::load(&context)?;
    let input_root = FixtureInputs::new(&fixture)?;
    let capture_root = capture_root(&input_root)?;
    let inputs = input_root.load(&context)?;
    let bindings = CASES
        .into_iter()
        .map(|case| candidate_binding(&capture_root.join(case.id()), case, &inputs))
        .collect::<Result<Vec<_>, _>>()?;
    assert_fixed_leaf_bindings(&bindings, &inputs, &fixture, &capture_root)?;
    println!(
        "{}",
        serde_json::to_string(&bindings).map_err(|error| error.to_string())?
    );
    Ok(())
}

fn capture_root(inputs: &FixtureInputs) -> Result<PathBuf, String> {
    let Some(root) = std::env::var_os("KLE_BULK_CLOSE_CAPTURE_ROOT") else {
        return inputs.record_media();
    };
    let root = PathBuf::from(root);
    if !root.is_dir() {
        return Err(format!(
            "capture root is not a directory: {}",
            root.display()
        ));
    }
    for case in CASES {
        let directory = root.join(case.id());
        if !directory.is_dir() {
            return Err(format!(
                "missing bulk-close capture directory: {}",
                directory.display()
            ));
        }
    }
    Ok(root)
}

fn assert_fixed_leaf_bindings(
    bindings: &[CandidateBinding<'_>],
    inputs: &super::super::ImmutableMappingInputs,
    fixture: &canonical::tests::OpenFixture,
    capture_root: &Path,
) -> Result<(), String> {
    let source_digest = sha256_hex(&fixture.source_bytes);
    assert_distinct(bindings.iter().map(|record| record.case));
    assert_distinct(bindings.iter().map(|record| record.leaf_id.as_str()));
    assert_distinct(
        bindings
            .iter()
            .map(|record| record.source_candidate_fingerprint),
    );
    for binding in bindings {
        assert_catalog_binding(binding, inputs)?;
        let local = capture_root
            .join(binding.case)
            .join("bulk-close-source-binding.json");
        let bytes = std::fs::read(local).map_err(|error| error.to_string())?;
        assert_eq!(binding.local_source_binding_sha256, sha256_hex(&bytes));
        assert_eq!(binding.source_closure_sha256, source_digest);
        assert!(binding.diagnostic_only);
    }
    assert_other_cases_rejected(bindings, inputs, capture_root)
}

fn assert_distinct<'a>(ids: impl Iterator<Item = &'a str>) {
    assert_eq!(ids.collect::<BTreeSet<_>>().len(), CASES.len());
}

fn assert_catalog_binding(
    binding: &CandidateBinding<'_>,
    inputs: &super::super::ImmutableMappingInputs,
) -> Result<(), String> {
    let leaf = inputs
        .manifest
        .leafs
        .iter()
        .find(|leaf| leaf.leaf_id == binding.leaf_id)
        .ok_or("bulk-close binding is not an actual canonical leaf")?;
    let branch = inputs
        .branches
        .branches
        .iter()
        .find(|branch| branch.branch_id == binding.source_branch_id)
        .ok_or("bulk-close binding has no catalog branch")?;
    assert_eq!(
        leaf.source_candidate_fingerprint,
        binding.source_candidate_fingerprint
    );
    assert!(
        leaf.source_branches
            .iter()
            .any(|id| id == binding.source_branch_id)
    );
    assert_eq!(
        binding.source_branch_excerpt_sha256,
        branch.source_excerpt_sha256
    );
    Ok(())
}

fn assert_other_cases_rejected(
    bindings: &[CandidateBinding<'_>],
    inputs: &super::super::ImmutableMappingInputs,
    capture_root: &Path,
) -> Result<(), String> {
    let sdk = SdkSourceRoot::open_default()?;
    for binding in bindings {
        let candidate = reviewed_bulk_close_candidate(
            &inputs.manifest.canonical_binding.structured,
            &sdk,
            BulkCloseCase::parse(binding.case)?.action(),
        )?;
        for other in bindings.iter().filter(|other| other.case != binding.case) {
            let result = bulk_close_candidate_input(
                &capture_root.join(other.case),
                BulkCloseCase::parse(other.case)?,
                candidate,
            );
            assert!(
                matches!(result, Err(error) if error == "bulk-close candidate differs from the observed source binding"),
                "cross-case candidate was not rejected by source binding"
            );
        }
    }
    Ok(())
}
