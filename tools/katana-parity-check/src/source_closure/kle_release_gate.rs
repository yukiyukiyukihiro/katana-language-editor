use super::requirement_reference_catalog::semantic_membership::canonical as semantic;
mod profile_validation;

use super::artifact_paths::ArtifactPaths;
use super::consumer_release_evidence::{
    ConsumerExecutionVerified, ConsumerReleaseEvidenceVerifier,
};
use super::fingerprint::sha256_hex;
use super::kle_release_evidence::KleReleaseEvidence;
use super::kle_release_evidence_integrity::{
    ExpectedKleReleaseEvidence, parse_and_validate_integrity, validate_kle_release_gate,
};
use super::load::LoadedArtifacts;

pub(super) fn validate(
    artifacts: &ArtifactPaths,
    loaded: &LoadedArtifacts,
    context: &semantic::ValidationContext,
    errors: &mut Vec<String>,
) -> Option<ConsumerExecutionVerified> {
    let GateInputs {
        artifact_root,
        evidence_bytes,
        source_closure_bytes,
    } = read_gate_inputs(artifacts, errors)?;
    if is_consumer_evidence(&evidence_bytes, errors)? {
        return validate_consumer_evidence(
            &artifact_root,
            &evidence_bytes,
            &source_closure_bytes,
            loaded,
            context,
            errors,
        );
    }
    validate_integrity_evidence(
        &artifact_root,
        &evidence_bytes,
        &source_closure_bytes,
        loaded,
        errors,
    );
    None
}

struct GateInputs {
    artifact_root: std::path::PathBuf,
    evidence_bytes: Vec<u8>,
    source_closure_bytes: Vec<u8>,
}

fn read_gate_inputs(artifacts: &ArtifactPaths, errors: &mut Vec<String>) -> Option<GateInputs> {
    let artifact_root = canonical_artifact_root(artifacts, errors)?;
    if !candidate_is_regular_file(artifacts, errors) {
        return None;
    }
    let evidence_bytes = read_required_gate_file(
        &artifacts.kle_release_evidence,
        "KLE release evidence is required but missing or unreadable",
        errors,
    )?;
    let source_closure_bytes = read_required_gate_file(
        &artifacts.source_closure,
        "KLE release evidence cannot read canonical source closure",
        errors,
    )?;
    Some(GateInputs {
        artifact_root,
        evidence_bytes,
        source_closure_bytes,
    })
}

fn canonical_artifact_root(
    artifacts: &ArtifactPaths,
    errors: &mut Vec<String>,
) -> Option<std::path::PathBuf> {
    let Some(artifact_root) = artifacts.source_closure.parent() else {
        errors.push("KLE release evidence has no canonical artifact root directory".to_string());
        return None;
    };
    Some(artifact_root.to_path_buf())
}

fn read_required_gate_file(
    path: &std::path::Path,
    error_label: &str,
    errors: &mut Vec<String>,
) -> Option<Vec<u8>> {
    match std::fs::read(path) {
        Ok(bytes) => Some(bytes),
        Err(error) => {
            errors.push(format!("{error_label} {}: {error}", path.display()));
            None
        }
    }
}

fn is_consumer_evidence(evidence_bytes: &[u8], errors: &mut Vec<String>) -> Option<bool> {
    match serde_json::from_slice::<serde_json::Value>(evidence_bytes) {
        Ok(value) => Some(
            value.get("schema").and_then(serde_json::Value::as_str)
                == Some("kle.consumer-release-evidence.v1"),
        ),
        Err(error) => {
            errors.push(format!("invalid release evidence JSON: {error}"));
            None
        }
    }
}

fn validate_consumer_evidence(
    artifact_root: &std::path::Path,
    evidence_bytes: &[u8],
    source_closure_bytes: &[u8],
    loaded: &LoadedArtifacts,
    context: &semantic::ValidationContext,
    errors: &mut Vec<String>,
) -> Option<ConsumerExecutionVerified> {
    match ConsumerReleaseEvidenceVerifier::validate_with_context(
        artifact_root,
        loaded,
        source_closure_bytes,
        evidence_bytes,
        context,
    ) {
        Ok(verified) => Some(verified),
        Err(error) => {
            errors.push(format!("KLE consumer release evidence: {error}"));
            None
        }
    }
}

fn validate_integrity_evidence(
    artifact_root: &std::path::Path,
    evidence_bytes: &[u8],
    source_closure_bytes: &[u8],
    loaded: &LoadedArtifacts,
    errors: &mut Vec<String>,
) {
    let evidence = match parse_and_validate_integrity(artifact_root, evidence_bytes) {
        Ok(evidence) => evidence,
        Err(error) => {
            errors.push(format!("KLE release evidence integrity: {error}"));
            return;
        }
    };
    validate_integrity_profile_gate(&evidence, source_closure_bytes, loaded, errors);
}

fn validate_integrity_profile_gate(
    evidence: &KleReleaseEvidence,
    source_closure_bytes: &[u8],
    loaded: &LoadedArtifacts,
    errors: &mut Vec<String>,
) {
    let leaf_stage_profiles = profile_validation::leaf_stage_profiles(loaded);
    let profile_fingerprints = profile_validation::profile_fingerprints(loaded);
    let canonical_root_sha256 = sha256_hex(source_closure_bytes);
    let expected = ExpectedKleReleaseEvidence {
        canonical_root_sha256: &canonical_root_sha256,
        release_profile_matrix_fingerprint: &loaded
            .source_closure
            .root
            .release_profile_matrix_fingerprint,
        profile_fingerprints: &profile_fingerprints,
        leaf_stage_profiles: &leaf_stage_profiles,
    };
    if let Err(error) = validate_kle_release_gate(evidence, Some(&expected)) {
        errors.push(error);
    }
}

fn candidate_is_regular_file(artifacts: &ArtifactPaths, errors: &mut Vec<String>) -> bool {
    match std::fs::symlink_metadata(&artifacts.kle_release_evidence) {
        Ok(metadata) if metadata.file_type().is_symlink() => errors.push(format!(
            "KLE release evidence must not be a symlink: {}",
            artifacts.kle_release_evidence.display()
        )),
        Ok(metadata) if !metadata.is_file() => errors.push(format!(
            "KLE release evidence must be a regular file: {}",
            artifacts.kle_release_evidence.display()
        )),
        Ok(_) => return true,
        Err(error) => errors.push(format!(
            "KLE release evidence is required but missing or unreadable {}: {error}",
            artifacts.kle_release_evidence.display()
        )),
    }
    false
}
