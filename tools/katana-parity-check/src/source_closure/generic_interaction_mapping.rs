use std::path::Path;

use serde::{Deserialize, Serialize};

use super::artifact_model::{BranchCatalogArtifact, LeafStatusRecord};
use super::canonical_leaf_binding::CanonicalLeafBindingEvidence;
use super::fingerprint::sha256_hex;

const SHA256_HEX_LENGTH: usize = 64;

mod consumer_plan;
mod declared_effect_kind;
pub(super) mod reviewed_catalog;
mod reviewed_search;
pub(super) mod reviewed_tab_popup;
pub(super) mod reviewed_text_edit;
mod validation;
pub(in crate::source_closure) use reviewed_search::{
    ReviewedSearchMapping, inspect_reviewed_search,
};

pub(crate) use declared_effect_kind::DeclaredEffectKind;

#[cfg(test)]
use validation::SCHEMA;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GenericInteractionMapping {
    schema: String,
    mappings: Vec<GenericInteractionMappingEntry>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct GenericInteractionMappingEntry {
    source_candidate_fingerprint: String,
    requirement_origin_span: String,
    source_branch_id: String,
    action_origin_id: String,
    required_profile_ids: Vec<String>,
    interaction: String,
    visible_path: Vec<String>,
    state_preconditions: Vec<String>,
    kuc_component: String,
    kle_public_show_signature: String,
    kle_opaque_transit: String,
    declared_effect_kind: DeclaredEffectKind,
    semantic_evidence: Vec<SemanticEvidence>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SemanticEvidence {
    source_path: String,
    source_sha256: String,
    branch_id: String,
    span_start_line: usize,
    span_end_line: usize,
    source_excerpt_sha256: String,
}

#[derive(Debug, Serialize)]
pub(crate) struct ConsumerArtifactPlan {
    schema: &'static str,
    #[serde(flatten)]
    provenance: ConsumerPlanProvenance,
    profile_id: String,
    stages: Vec<ConsumerArtifactStage>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct ConsumerPlanProvenance {
    pub(crate) run_id: String,
    pub(crate) source_closure_sha256: String,
    pub(crate) profile_fingerprint: String,
}

#[derive(Debug, Serialize)]
struct ConsumerArtifactStage {
    leaf_id: String,
    interaction: String,
}

fn fixed_source<'a>(
    sources: &[(&str, &str, &'a str)],
    path: &str,
    sha: &str,
) -> Result<&'a str, String> {
    let mut matching = sources
        .iter()
        .filter(|(candidate, _, _)| *candidate == path);
    let (_, digest, source) = matching
        .next()
        .ok_or_else(|| format!("reviewed source is missing: {path}"))?;
    if matching.next().is_some() || *digest != sha || sha256_hex(source.as_bytes()) != sha {
        return Err(format!("reviewed source identity differs: {path}"));
    }
    Ok(source)
}

impl GenericInteractionMapping {
    pub(crate) fn enrich(
        &self,
        evidence: &CanonicalLeafBindingEvidence,
        branches: &BranchCatalogArtifact,
    ) -> Result<Vec<LeafStatusRecord>, String> {
        validation::validate_schema(self)?;
        let mut projected = evidence.project_leafs(branches)?;
        let entries = validation::index_entries(self)?;
        let candidates = validation::candidate_index(evidence)?;
        if entries.len() != projected.len() {
            return Err("generic interaction mapping is not total over source candidates".into());
        }
        for leaf in &mut projected {
            let entry = entries
                .get(leaf.source_candidate_fingerprint.as_str())
                .ok_or_else(|| {
                    format!(
                        "generic interaction mapping is missing source candidate {}",
                        leaf.source_candidate_fingerprint
                    )
                })?;
            let candidate = candidates
                .get(leaf.source_candidate_fingerprint.as_str())
                .ok_or_else(|| "projected leaf has no structured candidate".to_string())?;
            validation::validate_identity(leaf, entry, candidate)?;
            validation::validate_semantics(entry)?;
            entry.apply_to(leaf);
        }
        Ok(projected)
    }

    pub(crate) fn read(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path)
            .map_err(|error| format!("failed to read generic interaction mapping: {error}"))?;
        serde_json::from_slice(&bytes)
            .map_err(|error| format!("failed to parse generic interaction mapping: {error}"))
    }
}

impl ConsumerPlanProvenance {
    fn is_valid(&self) -> bool {
        !self.run_id.is_empty()
            && !self.run_id.chars().any(char::is_whitespace)
            && valid_digest(&self.source_closure_sha256)
            && valid_digest(&self.profile_fingerprint)
    }
}

impl GenericInteractionMappingEntry {
    fn apply_to(&self, leaf: &mut LeafStatusRecord) {
        leaf.visible_path = self.visible_path.clone();
        leaf.state_preconditions = self.state_preconditions.clone();
        leaf.kuc_component = self.kuc_component.clone();
        leaf.kle_public_show_signature = self.kle_public_show_signature.clone();
        leaf.kle_opaque_transit = self.kle_opaque_transit.clone();
        leaf.declared_effect_kind = self.declared_effect_kind.as_str().into();
        leaf.storybook_stage_id = format!("kuc-stage:{}", leaf.source_candidate_fingerprint);
        leaf.status = "mapped_pending_evidence".into();
    }
}

pub(super) fn valid_digest(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(|digest| {
        digest.len() == SHA256_HEX_LENGTH
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

#[cfg(test)]
#[path = "generic_interaction_mapping_tests.rs"]
mod tests;
