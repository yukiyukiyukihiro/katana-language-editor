use super::requirement_reference_catalog::semantic_membership::canonical as semantic;
use std::path::Path;

use super::artifact_model::LeafStatusRecord;
use super::generic_interaction_mapping::DeclaredEffectKind;

mod model;
mod paths;
mod profiles;
mod reconstruction;
mod validation;

use model::{Bundle, SCHEMA};

const MAPPING_FILE: &str = "generic-interaction-mapping.json";

pub(super) struct ConsumerReleaseEvidenceVerifier;

pub(super) struct ConsumerExecutionVerified {
    _checked: (),
}

impl ConsumerReleaseEvidenceVerifier {
    pub(super) fn validate_no_host_effect_consumer_leafs(
        leafs: &[LeafStatusRecord],
    ) -> Result<(), String> {
        for leaf in leafs {
            let effect = DeclaredEffectKind::parse(&leaf.declared_effect_kind).ok_or_else(|| {
                format!(
                    "consumer artifact evidence has unsupported declared effect kind: leaf {} declares {}",
                    leaf.leaf_id, leaf.declared_effect_kind
                )
            })?;
            if effect != DeclaredEffectKind::KucRetainedUi {
                return Err(format!(
                    "consumer artifact evidence requires KUC-retained UI effects: leaf {} declares {}",
                    leaf.leaf_id, leaf.declared_effect_kind
                ));
            }
        }
        Ok(())
    }

    pub(super) fn validate_with_context(
        artifact_root: &Path,
        loaded: &super::load::LoadedArtifacts,
        source_bytes: &[u8],
        bundle_bytes: &[u8],
        context: &semantic::ValidationContext,
    ) -> Result<ConsumerExecutionVerified, String> {
        validation::validate_with_context(
            artifact_root,
            loaded,
            source_bytes,
            bundle_bytes,
            context,
        )?;
        Ok(ConsumerExecutionVerified { _checked: () })
    }
}

fn validate_bundle_schema(bundle: &Bundle) -> Result<(), String> {
    if bundle.schema != SCHEMA {
        return Err(format!(
            "unsupported consumer release evidence schema: {}",
            bundle.schema
        ));
    }
    Ok(())
}

fn validate_canonical_binding(
    loaded: &super::load::LoadedArtifacts,
    source_bytes: &[u8],
    context: &semantic::ValidationContext,
) -> Result<(), String> {
    let binding = &loaded.leaf_manifest.canonical_binding;
    let validated = binding
        .validate_with_context(
            &loaded.source_closure,
            &loaded.branch_catalog,
            source_bytes,
            context,
        )
        .map_err(|error| format!("leaf-manifest canonical binding: {error}"))?;
    validated.require_collection_ready(&binding.semantic_memberships)?;
    let errors = binding.source_completeness_errors();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "canonical binding is incomplete: {}",
            errors.join("; ")
        ))
    }
}

fn compare_values<T: serde::Serialize>(
    name: &str,
    expected: &[T],
    actual: &[T],
) -> Result<(), String> {
    let expected = expected
        .iter()
        .map(serde_json::to_vec)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("serialize expected {name}: {error}"))?;
    let actual = actual
        .iter()
        .map(serde_json::to_vec)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("serialize actual {name}: {error}"))?;
    if expected == actual {
        Ok(())
    } else {
        Err(format!("{name} differs from consumer reconstruction"))
    }
}

#[cfg(test)]
mod tests;
