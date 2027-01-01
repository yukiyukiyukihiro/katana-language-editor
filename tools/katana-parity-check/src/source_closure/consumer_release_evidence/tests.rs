use super::model::{Bundle, ProfileEvidence};
use super::profiles::{index_profiles, validate_profile_fingerprints};
use crate::source_closure::artifact_model::{
    KatanaHostE2eRequirement, KatanaHostE2eState, LeafStatusRecord, RequirementOrigin,
};

fn profile(profile_id: &str) -> ProfileEvidence {
    ProfileEvidence {
        profile_id: profile_id.into(),
        profile_fingerprint: format!("sha256:{profile_id}"),
        plan_sha256: "sha256:plan".into(),
        evidence_sha256: "sha256:evidence".into(),
    }
}

#[test]
fn bundle_rejects_unknown_fields() {
    let result = serde_json::from_str::<Bundle>(
        r#"{"schema":"kle.consumer-release-evidence.v1","run_id":"run","source_closure_sha256":"sha256:x","mapping_sha256":"sha256:y","profiles":[],"extra":true}"#,
    );
    assert!(result.is_err());
}

#[test]
fn profile_set_rejects_missing_duplicate_and_unknown_profiles() {
    assert!(index_profiles(&[profile("macos-latest"), profile("windows-latest")]).is_err());
    assert!(
        index_profiles(&[
            profile("macos-latest"),
            profile("macos-latest"),
            profile("ubuntu-latest")
        ])
        .is_err()
    );
    assert!(
        index_profiles(&[
            profile("macos-latest"),
            profile("windows-latest"),
            profile("unknown")
        ])
        .is_err()
    );
}

#[test]
fn profile_fingerprint_requires_one_matching_source_record() {
    let profiles = [
        profile("macos-latest"),
        profile("windows-latest"),
        profile("ubuntu-latest"),
    ];
    let result =
        index_profiles(&profiles).and_then(|indexed| validate_profile_fingerprints(&[], &indexed));
    assert!(result.is_err());
}

#[test]
fn reconstructed_arrays_reject_non_canonical_order() {
    assert!(super::compare_values("profiles", &["macos", "ubuntu"], &["ubuntu", "macos"]).is_err());
    assert!(super::compare_values("profiles", &["macos", "ubuntu"], &["macos"]).is_err());
    assert!(
        super::compare_values("profiles", &["macos", "ubuntu"], &["macos", "tampered"]).is_err()
    );
}

fn leaf(effect: &str) -> LeafStatusRecord {
    LeafStatusRecord {
        leaf_id: "leaf".into(),
        source_candidate_fingerprint: "sha256:candidate".into(),
        requirement_origin: RequirementOrigin {
            kind: "katana_source".into(),
            span: "source.rs:1".into(),
        },
        source_branches: vec!["branch".into()],
        action_origin_ids: vec!["action".into()],
        required_profile_ids: vec!["macos-latest".into()],
        visible_path: vec!["editor".into()],
        state_preconditions: vec!["editable".into()],
        kuc_component: "TextCommandSurface".into(),
        kle_public_show_signature: "show".into(),
        kle_opaque_transit: "transit".into(),
        declared_effect_kind: effect.into(),
        host_e2e: KatanaHostE2eRequirement {
            state: KatanaHostE2eState::Passing,
            adoption_issue_url: "https://github.com/example/issue".into(),
        },
        execution_id: None,
        storybook_stage_id: "stage".into(),
        status: "mapped_pending_evidence".into(),
    }
}

#[test]
fn no_host_effect_consumer_evidence_is_fail_closed() {
    for effect in [
        "in_process_host_effect",
        "native_external_host_effect",
        "unrecognized_effect",
    ] {
        let result =
            super::ConsumerReleaseEvidenceVerifier::validate_no_host_effect_consumer_leafs(&[
                leaf(effect),
            ]);
        assert!(matches!(result, Err(error) if error.contains(effect)));
    }
    assert!(matches!(
        super::ConsumerReleaseEvidenceVerifier::validate_no_host_effect_consumer_leafs(&[leaf(
            "kuc_retained_ui_effect"
        )]),
        Ok(())
    ));
}
