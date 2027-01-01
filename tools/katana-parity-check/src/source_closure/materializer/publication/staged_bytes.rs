use std::fs;

use super::super::PreparedArtifacts;
use super::{PublicationPaths, semantic};

pub(super) struct StagedBytes {
    source: Vec<u8>,
    branch: Vec<u8>,
    leaf: Vec<u8>,
    source_proof:
        Result<crate::source_closure::source_reference_closure::ValidatedSourceBytes, String>,
}

impl StagedBytes {
    pub(super) fn validate(
        prepared: &PreparedArtifacts,
        validated: &semantic::ValidatedMembership,
        context: &semantic::ValidationContext,
    ) -> Result<(Self, semantic::ValidatedMembership), String> {
        let source_bytes = prepared.source.publication_bytes()?;
        let branch_bytes = json_bytes(&prepared.branches).map_err(|e| e.to_string())?;
        let leaf_bytes = json_bytes(&prepared.leaf).map_err(|e| e.to_string())?;
        let binding = &prepared.leaf.canonical_binding;
        let checked = binding.validate_with_context(
            &prepared.source,
            &prepared.branches,
            &source_bytes,
            context,
        )?;
        validated.require_identity(&binding.semantic_memberships)?;
        let source_proof = validated.source_reference().and_then(|reference| {
            reference.bind_final_leaf(&source_bytes, &branch_bytes, &leaf_bytes)
        });
        Ok((
            Self {
                source: source_bytes,
                branch: branch_bytes,
                leaf: leaf_bytes,
                source_proof,
            },
            checked,
        ))
    }

    pub(super) fn issue_publication_proof(
        &self,
        prepared: &PreparedArtifacts,
        checked: &semantic::ValidatedMembership,
    ) -> Result<semantic::SemanticPublicationProof, String> {
        let proof = semantic::SemanticPublicationProof::issue(
            checked,
            &prepared.leaf.canonical_binding.semantic_memberships,
            &self.source,
            &self.branch,
            &self.leaf,
        )?;
        self.require_source_proof()?;
        checked.require_source_bytes(
            &self.source,
            &self.branch,
            &prepared.leaf.canonical_binding,
        )?;
        Ok(proof)
    }

    pub(super) fn issue_collection_proof(
        &self,
        prepared: &PreparedArtifacts,
        checked: &semantic::ValidatedMembership,
    ) -> Result<semantic::SemanticCollectionProof, String> {
        let proof = semantic::SemanticCollectionProof::issue(
            checked,
            &prepared.leaf.canonical_binding.semantic_memberships,
            &self.source,
            &self.branch,
            &self.leaf,
        )?;
        self.require_source_proof()?;
        checked.require_source_bytes(
            &self.source,
            &self.branch,
            &prepared.leaf.canonical_binding,
        )?;
        Ok(proof)
    }

    fn require_source_proof(&self) -> Result<(), String> {
        let proof = self.source_proof.as_ref().map_err(Clone::clone)?;
        proof.require_sdk()?;
        proof.verify(&self.source, &self.branch, &self.leaf)
    }

    pub(super) fn write(
        &self,
        prepared: &PreparedArtifacts,
        paths: &PublicationPaths<'_>,
    ) -> Result<(), String> {
        let action_bytes = json_bytes(&prepared.actions)
            .map_err(|error| format!("failed to write action-origins artifact: {error}"))?;
        let native_target_bytes = json_bytes(&prepared.native_target).map_err(|error| {
            format!("failed to write source-derived native target artifact: {error}")
        })?;
        fs::write(paths.source_temp, &self.source)
            .map_err(|error| format!("failed to finalize source-closure artifact: {error}"))?;
        fs::write(paths.branch_temp, &self.branch)
            .map_err(|error| format!("failed to finalize branch-catalog artifact: {error}"))?;
        fs::write(paths.action_temp, action_bytes)
            .map_err(|error| format!("failed to finalize action-origins artifact: {error}"))?;
        fs::write(paths.leaf_temp, &self.leaf)
            .map_err(|error| format!("failed to finalize leaf manifest artifact: {error}"))?;
        fs::write(paths.native_target_temp, native_target_bytes).map_err(|error| {
            format!("failed to finalize source-derived native target artifact: {error}")
        })?;
        let context_menu_bytes = json_bytes(&prepared.context_menu)
            .map_err(|error| format!("failed to write context-menu target manifest: {error}"))?;
        fs::write(paths.context_menu_temp, context_menu_bytes)
            .map_err(|error| format!("failed to finalize context-menu target manifest: {error}"))?;
        Ok(())
    }
}

fn json_bytes(value: &impl serde::Serialize) -> serde_json::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}
