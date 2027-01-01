use super::super::requirement_reference_catalog::semantic_membership::canonical as semantic;
use std::fs;
use std::path::Path;

use super::super::artifact_model::{LeafStatusRecord, SourceClosureArtifact};
use super::super::fingerprint::sha256_hex;
use super::super::generic_interaction_mapping::GenericInteractionMapping;
use super::super::load::LoadedArtifacts;
use super::model::{self, Bundle};
use super::paths::{self, safe_file};
use super::profiles::{index_profiles, validate_profile_fingerprints};
use super::{
    ConsumerReleaseEvidenceVerifier, MAPPING_FILE, compare_values, reconstruction,
    validate_bundle_schema,
};

pub(super) fn validate_with_context(
    artifact_root: &Path,
    loaded: &LoadedArtifacts,
    source_bytes: &[u8],
    bundle_bytes: &[u8],
    context: &semantic::ValidationContext,
) -> Result<(), String> {
    let (bundle, root, source_hash) =
        load_bundle_and_source(artifact_root, loaded, source_bytes, bundle_bytes)?;
    super::validate_canonical_binding(loaded, source_bytes, context)?;
    let (mapping, enriched) = load_validated_mapping(&root, &bundle, loaded)?;
    let profiles = index_profiles(&bundle.profiles)?;
    validate_profile_fingerprints(&loaded.source_closure.profiles, &profiles)?;
    validate_reconstructed_contents(
        &root,
        loaded,
        &mapping,
        &bundle,
        &source_hash,
        &profiles,
        enriched,
    )
}

fn load_bundle_and_source(
    artifact_root: &Path,
    loaded: &LoadedArtifacts,
    source_bytes: &[u8],
    bundle_bytes: &[u8],
) -> Result<(Bundle, std::path::PathBuf, String), String> {
    let bundle: Bundle = serde_json::from_slice(bundle_bytes)
        .map_err(|error| format!("consumer release evidence bundle is invalid: {error}"))?;
    validate_bundle_schema(&bundle)?;
    let source: SourceClosureArtifact = serde_json::from_slice(source_bytes)
        .map_err(|error| format!("consumer release source closure is invalid: {error}"))?;
    compare_values(
        "source-closure snapshot",
        std::slice::from_ref(&source),
        std::slice::from_ref(&loaded.source_closure),
    )?;
    let root = paths::safe_root(artifact_root)?;
    let source_hash = sha256_hex(source_bytes);
    if bundle.source_closure_sha256 != source_hash {
        return Err("consumer release bundle source closure hash differs".into());
    }
    Ok((bundle, root, source_hash))
}

fn load_validated_mapping(
    root: &Path,
    bundle: &Bundle,
    loaded: &LoadedArtifacts,
) -> Result<(GenericInteractionMapping, Vec<LeafStatusRecord>), String> {
    let mapping_path = safe_file(root, MAPPING_FILE, "mapping")?;
    let mapping_bytes =
        fs::read(&mapping_path).map_err(|error| format!("mapping cannot be read: {error}"))?;
    if bundle.mapping_sha256 != sha256_hex(&mapping_bytes) {
        return Err("consumer release bundle mapping hash differs".into());
    }
    let mapping: GenericInteractionMapping = serde_json::from_slice(&mapping_bytes)
        .map_err(|error| format!("consumer release mapping is invalid: {error}"))?;
    let enriched = mapping.enrich(
        &loaded.leaf_manifest.canonical_binding,
        &loaded.branch_catalog,
    )?;
    ConsumerReleaseEvidenceVerifier::validate_no_host_effect_consumer_leafs(&enriched)?;
    Ok((mapping, enriched))
}

fn validate_reconstructed_contents(
    root: &Path,
    loaded: &LoadedArtifacts,
    mapping: &GenericInteractionMapping,
    bundle: &Bundle,
    source_hash: &str,
    profiles: &std::collections::BTreeMap<&str, &model::ProfileEvidence>,
    enriched: Vec<LeafStatusRecord>,
) -> Result<(), String> {
    let expected = reconstruction::reconstruct(
        root,
        loaded,
        mapping,
        bundle,
        source_hash,
        profiles,
        enriched,
    )?;
    compare_reconstructed_values(&expected, loaded)
}

fn compare_reconstructed_values(
    expected: &reconstruction::Reconstruction,
    loaded: &LoadedArtifacts,
) -> Result<(), String> {
    compare_values(
        "leaf-manifest leafs",
        &expected.leafs,
        &loaded.leaf_manifest.leafs,
    )?;
    compare_values(
        "execution-record executions",
        &expected.executions,
        &loaded.execution_record.executions,
    )?;
    compare_values(
        "storybook-artifacts",
        &expected.storybook,
        &loaded.storybook.artifacts,
    )
}
