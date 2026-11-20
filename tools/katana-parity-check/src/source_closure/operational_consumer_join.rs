use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
use std::path::Path;

use super::super::artifact_paths::ArtifactPaths;
use super::super::artifact_validator::SourceClosureArtifactValidator;
use super::super::consumer_artifact_intake::ConsumerArtifactIntake;
use super::super::consumer_join_publication::ConsumerJoinPublication;
use super::super::consumer_release_evidence::ConsumerReleaseEvidenceVerifier;
use super::super::fingerprint::sha256_hex;
use super::super::generic_interaction_mapping::{
    ConsumerPlanProvenance, GenericInteractionMapping,
};
use super::super::operational_cli::CliOptions;
use super::{ImmutableMappingInputs, load_immutable_inputs_with_context, write_json};
use inputs::{copy_source_inputs, read_regular, write_bytes};

#[path = "operational_consumer_join/inputs.rs"]
mod inputs;
#[path = "consumer_join_records.rs"]
mod records;
#[path = "operational_consumer_join/source_authority.rs"]
mod source_authority;

#[cfg(test)]
#[path = "operational_consumer_join_tests.rs"]
mod tests;

const PROFILE_OPTIONS: [(&str, &str); 3] = [
    ("macos-latest", "macos-artifact"),
    ("windows-latest", "windows-artifact"),
    ("ubuntu-latest", "linux-artifact"),
];

pub(super) fn publish(options: &CliOptions) -> Result<(), String> {
    let context = semantic::ValidationContext::new()?;
    let inputs = load_immutable_inputs_with_context(options, &context)?;
    validate_collection_inputs(&inputs, &context)?;
    let mapping_bytes = read_regular(Path::new(options.one("mapping")?))?;
    let mapping: GenericInteractionMapping = serde_json::from_slice(&mapping_bytes)
        .map_err(|error| format!("consumer join mapping is invalid: {error}"))?;
    let run_id = options.one("run-id")?;
    let leafs = mapping.enrich(&inputs.manifest.canonical_binding, &inputs.branches)?;
    ConsumerReleaseEvidenceVerifier::validate_no_host_effect_consumer_leafs(&leafs)?;
    let mut records = records::ConsumerJoinRecords::new(leafs);
    ConsumerJoinPublication::publish(Path::new(options.one("output-dir")?), |staging| {
        let profile = ProfileCopy {
            inputs: &inputs,
            mapping: &mapping,
            run_id,
            staging,
        };
        publish_staging(options, &context, &profile, &mapping_bytes, &mut records)
    })
}

fn validate_collection_inputs(
    inputs: &ImmutableMappingInputs,
    context: &semantic::ValidationContext,
) -> Result<(), String> {
    let binding = &inputs.manifest.canonical_binding;
    inputs
        .validated_membership
        .require_collection_ready(&binding.semantic_memberships)?;
    let source = inputs.source.publication_bytes()?;
    if sha256_hex(&source) != inputs.source_sha256 {
        return Err("consumer join source bytes differ from validated input".into());
    }
    let validated = source_authority::validate(inputs, &source, context)?;
    let unresolved = validated.source_completeness_errors(&source, &inputs.branches, binding)?;
    if !unresolved.is_empty() {
        return Err(format!(
            "consumer join requires complete source semantics: {}",
            unresolved.join("; ")
        ));
    }
    Ok(())
}

fn publish_staging(
    options: &CliOptions,
    context: &semantic::ValidationContext,
    profile: &ProfileCopy<'_>,
    mapping_bytes: &[u8],
    records: &mut records::ConsumerJoinRecords,
) -> Result<(), String> {
    let staging = profile.staging;
    copy_source_inputs(options, profile.inputs, staging)?;
    write_bytes(
        &staging.join("generic-interaction-mapping.json"),
        mapping_bytes,
    )?;
    let profiles = copy_profiles(options, profile, records)?;
    records.write(staging, &profile.inputs.manifest)?;
    let bundle = serde_json::json!({
        "schema": "kle.consumer-release-evidence.v1",
        "run_id": profile.run_id,
        "source_closure_sha256": profile.inputs.source_sha256,
        "mapping_sha256": sha256_hex(mapping_bytes),
        "profiles": profiles,
    });
    write_json(
        &staging.join("kle-release-evidence.json"),
        &bundle,
        "consumer release bundle",
    )?;
    SourceClosureArtifactValidator::validate_for_mode_with_context(
        &ArtifactPaths::from_dir(staging),
        crate::source_closure::artifact_validator::ArtifactValidationMode::KleRelease,
        context,
    )
}

fn copy_profiles(
    options: &CliOptions,
    profile_copy: &ProfileCopy<'_>,
    records: &mut records::ConsumerJoinRecords,
) -> Result<Vec<serde_json::Value>, String> {
    PROFILE_OPTIONS
        .iter()
        .map(|(profile, key)| profile_copy.copy(profile, Path::new(options.one(key)?), records))
        .collect()
}

struct ProfileCopy<'a> {
    inputs: &'a ImmutableMappingInputs,
    mapping: &'a GenericInteractionMapping,
    run_id: &'a str,
    staging: &'a Path,
}

impl ProfileCopy<'_> {
    fn copy(
        &self,
        profile_id: &str,
        source: &Path,
        records: &mut records::ConsumerJoinRecords,
    ) -> Result<serde_json::Value, String> {
        let profile_fingerprint = self.profile_fingerprint(profile_id)?;
        let plan = self.mapping.consumer_plan(
            &self.inputs.manifest.canonical_binding,
            &self.inputs.branches,
            profile_id,
            ConsumerPlanProvenance {
                run_id: self.run_id.to_owned(),
                source_closure_sha256: self.inputs.source_sha256.clone(),
                profile_fingerprint: profile_fingerprint.to_owned(),
            },
        )?;
        let plan_bytes = serde_json::to_vec(&plan).map_err(|error| error.to_string())?;
        let validated = ConsumerArtifactIntake::validate_profile_artifact(&plan_bytes, source)?;
        let destination = self.staging.join("consumer").join(profile_id);
        std::fs::create_dir_all(&destination).map_err(|error| error.to_string())?;
        copy_stage_artifacts(&validated, source, &destination)?;
        records.add_profile(profile_id, &validated)?;
        let evidence_bytes = read_regular(&source.join("kle-consumer-artifact-evidence.json"))?;
        write_bytes(
            &destination.join("kle-consumer-artifact-evidence.json"),
            &evidence_bytes,
        )?;
        ConsumerArtifactIntake::validate_profile_artifact(&plan_bytes, &destination)?;
        Ok(serde_json::json!({
            "profile_id": profile_id, "profile_fingerprint": profile_fingerprint,
            "plan_sha256": sha256_hex(&plan_bytes), "evidence_sha256": sha256_hex(&evidence_bytes),
        }))
    }

    fn profile_fingerprint(&self, profile_id: &str) -> Result<&str, String> {
        let mut profiles = self
            .inputs
            .source
            .profiles
            .iter()
            .filter(|p| p.id == profile_id);
        match (profiles.next(), profiles.next()) {
            (Some(profile), None) => Ok(&profile.fingerprint),
            _ => Err("consumer join requires one source profile record".into()),
        }
    }
}

fn copy_stage_artifacts(
    validated: &super::super::consumer_artifact_intake::ValidatedConsumerArtifact,
    source: &Path,
    destination: &Path,
) -> Result<(), String> {
    for stage in validated.stages() {
        for suffix in [".png", ".consumer-artifact.json", ".unicode-evidence.json"] {
            let filename = format!("{}{suffix}", stage.stage_id);
            write_bytes(
                &destination.join(&filename),
                &read_regular(&source.join(filename))?,
            )?;
        }
    }
    Ok(())
}
