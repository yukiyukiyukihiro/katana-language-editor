use super::super::artifact_validator::{ArtifactValidationMode, SourceClosureArtifactValidator};
use super::super::load::read_artifact;
use super::super::model::{
    ActionOriginsArtifact, BranchCatalogArtifact, ExecutionRecordArtifact, KatanaHostE2eState,
    LeafManifestArtifact, SourceClosureArtifact, StorybookArtifacts,
};
use super::validator_test_support::{complete_artifacts, write_file};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[path = "validator_tests/leaf_profile_partition.rs"]
mod leaf_profile_partition;
#[path = "validator_tests/storybook_scope.rs"]
mod storybook_scope;
#[path = "validator_tests/validator_artifact_boundary.rs"]
mod validator_artifact_boundary;
#[path = "validator_tests/validator_execution_kind.rs"]
mod validator_execution_kind;
#[path = "validator_tests/validator_external.rs"]
mod validator_external;
#[path = "validator_tests/validator_mode.rs"]
mod validator_mode;

#[path = "validator_tests_support.rs"]
mod support;
use support::*;

#[test]
fn full_rejects_explicit_downstream_host_boundary() -> TestResult {
    let message = reject_full_downstream()?;
    assert!(message.contains("requires a passing KatanA host E2E execution id"));
    Ok(())
}

#[test]
fn rc_rejects_premature_host_execution_claim() -> TestResult {
    let message = reject_rc_host_claim()?;
    assert!(message.contains("must declare downstream_required"));
    assert!(message.contains("must not claim KatanA host execution"));
    Ok(())
}

#[cfg(unix)]
#[test]
fn kle_release_rejects_symlinked_candidate_artifact() -> TestResult {
    let message = reject_symlink_candidate()?;
    assert!(message.contains("KLE release evidence must not be a symlink"));
    Ok(())
}

#[test]
fn rejects_profile_mismatch() -> TestResult {
    let message = reject_profile_mismatch()?;
    assert!(message.contains("invalid/missing"));
    Ok(())
}

#[test]
fn rejects_static_leaf_claims() -> TestResult {
    reject_leaf_change(
        "katana-parity-source-closure-static-leaf",
        |leaf_root| leaf_root.root.static_leaf_count = Some(1),
        &["static leaf count"],
    )
}

#[test]
fn rejects_candidate_leaf_status() -> TestResult {
    reject_leaf_change(
        "katana-parity-source-closure-leaf-status-candidate",
        |leaf_root| leaf_root.leafs[0].status = "candidate".to_string(),
        &["invalid status"],
    )
}

#[test]
fn rejects_pending_leaf_status() -> TestResult {
    reject_leaf_change(
        "katana-parity-source-closure-leaf-status-pending",
        |leaf_root| leaf_root.leafs[0].status = "pending".to_string(),
        &["invalid status"],
    )
}

#[test]
fn rejects_not_executed_execution_status() -> TestResult {
    reject_execution_change(
        "execution-status-not-executed",
        |root| {
            root.executions[0].status = "not_executed".to_string();
        },
        "execution-record execution exec-format-bold has placeholder or invalid fields",
    )
}

#[test]
fn rejects_missing_execution_and_storybook_coverage_for_declared_leaf() -> TestResult {
    reject_leaf_change(
        "katana-parity-source-closure-missing-leaf-coverage",
        |leaf_root| {
            let mut uncovered = leaf_root.leafs[0].clone();
            uncovered.leaf_id = "menu.editor.format_italic".to_string();
            uncovered.execution_id = Some("exec-format-italic".to_string());
            uncovered.storybook_stage_id = "story-format-italic".to_string();
            leaf_root.leafs.push(uncovered);
        },
        &[
            "execution-record is missing required leaf execution",
            "storybook-artifacts is missing required leaf artifact",
        ],
    )
}

#[test]
fn rejects_storybook_stage_mismatch_for_declared_leaf() -> TestResult {
    reject_leaf_change(
        "katana-parity-source-closure-storybook-stage-mismatch",
        |leaf_root| leaf_root.leafs[0].storybook_stage_id = "story-format-italic".to_string(),
        &["storybook-artifacts is missing declared stage"],
    )
}

#[test]
fn rejects_missing_execution_profile_for_declared_leaf() -> TestResult {
    reject_execution_change(
        "missing-execution-profile",
        |root| {
            root.executions
                .retain(|row| row.execution_profile_id == "ubuntu-latest");
        },
        "execution-record is missing required profile",
    )
}

#[test]
fn rejects_missing_storybook_profile_for_declared_leaf() -> TestResult {
    reject_story_change(
        "missing-storybook-profile",
        |_, root| {
            root.artifacts
                .retain(|row| row.profile_id == "ubuntu-latest");
            Ok(())
        },
        "storybook-artifacts is missing required profile",
        Some(ArtifactValidationMode::Full),
    )
}

#[test]
fn rejects_missing_storybook_media_file() -> TestResult {
    reject_story_change(
        "missing-storybook-media",
        |dir, root| {
            std::fs::remove_file(dir.join(&root.artifacts[0].media_path))?;
            Ok(())
        },
        "media is missing",
        None,
    )
}

#[test]
fn rejects_storybook_media_hash_mismatch() -> TestResult {
    reject_story_change(
        "storybook-media-hash",
        |_, root| {
            root.artifacts[0].media_sha256 =
                super::super::fingerprint::sha256_hex(b"tampered hash");
            Ok(())
        },
        "media hash does not match",
        None,
    )
}

#[test]
fn rejects_non_png_or_unnumbered_storybook_media() -> TestResult {
    reject_story_change(
        "invalid-storybook-media",
        |dir, root| {
            let artifact = &mut root.artifacts[0];
            artifact.media_path = "media/story-format-bold-1.png".to_string();
            let bytes = b"\x89PNG\r\n\x1a\n";
            artifact.media_sha256 = super::super::fingerprint::sha256_hex(bytes);
            std::fs::write(dir.join(&artifact.media_path), bytes)?;
            Ok(())
        },
        "must be a numbered PNG stage",
        None,
    )
}
