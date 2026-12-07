use super::requirement_reference_catalog::semantic_membership::canonical as semantic;
use std::io::Write;
use std::path::Path;

use super::artifact_model::{BranchCatalogArtifact, LeafManifestArtifact, SourceClosureArtifact};
use super::generic_interaction_mapping;
use super::operational_cli::CliOptions;

pub(super) mod bulk_close_candidate;
#[path = "operational_consumer_join.rs"]
mod consumer_join;
#[path = "operational_generic_mapping/host_effect_plan.rs"]
pub(super) mod host_effect_plan;
#[path = "operational_generic_mapping/host_workflow_total.rs"]
pub(super) mod host_workflow_total;

pub(super) fn join_consumer_artifacts(options: &CliOptions) -> Result<(), String> {
    consumer_join::publish(options)
}

pub(super) fn emit_host_effect_plan(options: &CliOptions) -> Result<(), String> {
    host_effect_plan::emit(options)
}

pub(super) fn validate_host_effect_plan(options: &CliOptions) -> Result<(), String> {
    host_effect_plan::validate(options)
}

pub(super) fn validate_host_effect_binding(options: &CliOptions) -> Result<(), String> {
    host_effect_plan::validate_binding(options)
}

pub(super) fn emit_host_effect_binding(options: &CliOptions) -> Result<(), String> {
    host_effect_plan::emit_binding(options)
}

struct ImmutableMappingInputs {
    manifest: LeafManifestArtifact,
    branches: BranchCatalogArtifact,
    source: SourceClosureArtifact,
    source_sha256: String,
    validated_membership: semantic::ValidatedMembership,
}

pub(super) fn emit_consumer_plan(options: &CliOptions) -> Result<(), String> {
    let output = Path::new(options.one("output")?);
    if output.exists() {
        return Err(format!(
            "refusing to overwrite consumer plan: {}",
            output.display()
        ));
    }
    let plan = verified_consumer_plan(options)?;
    write_json(output, &plan, "consumer plan")
}

pub(super) fn validate_consumer_artifact(options: &CliOptions) -> Result<(), String> {
    let plan = verified_consumer_plan(options)?;
    let bytes = serde_json::to_vec(&plan)
        .map_err(|error| format!("failed to serialize verified consumer plan: {error}"))?;
    super::consumer_artifact_intake::ConsumerArtifactIntake::validate_profile_artifact(
        &bytes,
        Path::new(options.one("artifact-dir")?),
    )
    .map(|_| ())
}

fn verified_consumer_plan(
    options: &CliOptions,
) -> Result<generic_interaction_mapping::ConsumerArtifactPlan, String> {
    let inputs = load_immutable_inputs(options)?;
    let mapping = generic_interaction_mapping::GenericInteractionMapping::read(Path::new(
        options.one("mapping")?,
    ))?;
    let profile = options.one("profile-id")?;
    let profiles = inputs
        .source
        .profiles
        .iter()
        .filter(|record| record.id == profile)
        .collect::<Vec<_>>();
    let [record] = profiles.as_slice() else {
        return Err("consumer plan requires exactly one matching source profile".into());
    };
    let provenance = generic_interaction_mapping::ConsumerPlanProvenance {
        run_id: options.one("run-id")?.to_owned(),
        source_closure_sha256: inputs.source_sha256,
        profile_fingerprint: record.fingerprint.clone(),
    };
    mapping.consumer_plan(
        &inputs.manifest.canonical_binding,
        &inputs.branches,
        profile,
        provenance,
    )
}

pub(super) fn enrich_leaf_manifest(options: &CliOptions) -> Result<(), String> {
    let mut inputs = load_immutable_inputs(options)?;
    let mapping = Path::new(options.one("mapping")?);
    let output = Path::new(options.one("output")?);
    if output.exists() {
        return Err(format!(
            "refusing to overwrite enriched leaf manifest: {}",
            output.display()
        ));
    }
    let mapping = generic_interaction_mapping::GenericInteractionMapping::read(mapping)?;
    inputs.manifest.leafs = inputs
        .manifest
        .canonical_binding
        .enrich_leafs(&inputs.branches, &mapping)?;
    publish_enriched_manifest(output, &inputs.manifest, &inputs.validated_membership)
}

pub(super) fn emit_annotation_catalog(options: &CliOptions) -> Result<(), String> {
    let inputs = load_immutable_inputs(options)?;
    let output = Path::new(options.one("output")?);
    if output.exists() {
        return Err(format!(
            "refusing to overwrite generic interaction annotation catalog: {}",
            output.display()
        ));
    }
    let catalog = inputs
        .manifest
        .canonical_binding
        .annotation_catalog(&inputs.branches)?;
    write_json(output, &catalog, "generic interaction annotation catalog")
}

fn load_immutable_inputs(options: &CliOptions) -> Result<ImmutableMappingInputs, String> {
    let context = semantic::ValidationContext::new()?;
    load_immutable_inputs_with_context(options, &context)
}

fn load_immutable_inputs_with_context(
    options: &CliOptions,
    context: &semantic::ValidationContext,
) -> Result<ImmutableMappingInputs, String> {
    let input = Path::new(options.one("input")?);
    let source_closure = Path::new(options.one("source-closure")?);
    let branches = Path::new(options.one("branches")?);
    let manifest = read_json::<LeafManifestArtifact>(input, "leaf manifest")?;
    let source_bytes = std::fs::read(source_closure)
        .map_err(|error| format!("failed to read source closure: {error}"))?;
    let source_closure: SourceClosureArtifact = serde_json::from_slice(&source_bytes)
        .map_err(|error| format!("failed to parse source closure: {error}"))?;
    let branches = read_json::<BranchCatalogArtifact>(branches, "branch catalog")?;
    super::requirement_binding::RequirementBindingResult::ensure_same_root(
        &source_closure.root,
        &manifest.root,
    )?;
    let validated_membership = manifest
        .canonical_binding
        .validate_with_context(&source_closure, &branches, &source_bytes, context)
        .map_err(|error| format!("leaf manifest canonical binding: {error}"))?;
    Ok(ImmutableMappingInputs {
        manifest,
        validated_membership,
        branches,
        source: source_closure,
        source_sha256: super::fingerprint::sha256_hex(&source_bytes),
    })
}

fn publish_enriched_manifest(
    path: &Path,
    manifest: &LeafManifestArtifact,
    validated: &semantic::ValidatedMembership,
) -> Result<(), String> {
    validated.require_publication(&manifest.canonical_binding.semantic_memberships)?;
    write_json(path, manifest, "enriched leaf manifest")
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path, name: &str) -> Result<T, String> {
    let bytes = std::fs::read(path).map_err(|error| format!("failed to read {name}: {error}"))?;
    serde_json::from_slice(&bytes).map_err(|error| format!("failed to parse {name}: {error}"))
}

fn canonical_json_bytes<T: serde::Serialize>(value: &T, name: &str) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(value)
        .map_err(|error| format!("failed to serialize {name}: {error}"))?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn write_json<T: serde::Serialize>(path: &Path, value: &T, name: &str) -> Result<(), String> {
    let bytes = canonical_json_bytes(value, name)?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| format!("failed to create {name}: {error}"))?;
    file.write_all(&bytes)
        .map_err(|error| format!("failed to write {name}: {error}"))
}

#[cfg(test)]
#[path = "operational_generic_mapping/semantic_publication_tests.rs"]
mod semantic_publication_tests;

#[cfg(test)]
#[path = "operational_generic_mapping/immutable_output_tests.rs"]
mod immutable_output_tests;
