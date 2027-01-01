use std::collections::BTreeSet;

use super::super::{
    ExpectedKleReleaseEvidence, validate_expected_binding, validate_kle_release_gate,
};
use super::{
    CANONICAL_PROFILE_IDS, FixtureBuilder, KleReleaseEvidence, bindings, evidence, failure,
    profile_fingerprints, sha256_hex,
};

#[test]
fn rejects_missing_or_mismatched_binding_and_unverified_legacy_receipts() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let evidence = evidence(&fixture)?;
    failure(
        validate_expected_binding(&evidence, None),
        "expected canonical root/profile/leaf-stage",
    )?;

    assert_wrong_expected_bindings(&evidence)
}

fn assert_wrong_expected_bindings(evidence: &KleReleaseEvidence) -> Result<(), String> {
    let expected_bindings = bindings(evidence);
    let profile_fingerprints = profile_fingerprints(evidence);
    let wrong_root = sha256_hex(b"other-root");
    let root = &evidence.source_closure_root_sha256;
    for (root, matrix, message) in [
        (wrong_root.as_str(), "matrix", "root differs"),
        (root.as_str(), "other-matrix", "profile matrix differs"),
    ] {
        let expected = expected_binding(root, matrix, &profile_fingerprints, &expected_bindings);
        failure(
            validate_expected_binding(evidence, Some(&expected)),
            message,
        )?;
    }
    let expected = expected_binding(root, "matrix", &profile_fingerprints, &expected_bindings);
    failure(
        validate_kle_release_gate(evidence, Some(&expected)),
        "legacy KLE receipt evidence",
    )
}

fn expected_binding<'a>(
    root: &'a str,
    matrix: &'a str,
    profiles: &'a std::collections::BTreeMap<String, String>,
    leaves: &'a BTreeSet<(String, String, String)>,
) -> ExpectedKleReleaseEvidence<'a> {
    ExpectedKleReleaseEvidence {
        canonical_root_sha256: root,
        release_profile_matrix_fingerprint: matrix,
        profile_fingerprints: profiles,
        leaf_stage_profiles: leaves,
    }
}

#[test]
fn rejects_copied_matrix_header_with_changed_profile_fingerprint() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let mut evidence = evidence(&fixture)?;
    let expected_bindings = bindings(&evidence);
    let profile_fingerprints = profile_fingerprints(&evidence);
    evidence.profiles[0].profile_fingerprint = "invented-fingerprint".to_string();
    for record in evidence
        .records
        .iter_mut()
        .filter(|record| record.profile_id == CANONICAL_PROFILE_IDS[0])
    {
        record.profile_fingerprint = "invented-fingerprint".to_string();
    }
    let expected = ExpectedKleReleaseEvidence {
        canonical_root_sha256: &evidence.source_closure_root_sha256,
        release_profile_matrix_fingerprint: "matrix",
        profile_fingerprints: &profile_fingerprints,
        leaf_stage_profiles: &expected_bindings,
    };
    failure(
        validate_expected_binding(&evidence, Some(&expected)),
        "profile fingerprints differ",
    )
}
