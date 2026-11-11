use super::requirement_reference_catalog::semantic_membership::canonical as semantic;
mod evidence;
mod preparation;
pub(crate) mod publication;
mod scan;
mod source_candidate_inspection;

use evidence::EvidenceCapture;

#[cfg(test)]
pub(crate) use publication::PublicationPaths;

use std::path::{Path, PathBuf};

use super::context_menu_manifest;
use super::model::{
    ActionOriginsArtifact, BranchCatalogArtifact, LeafManifestArtifact, SourceClosureArtifact,
    SourceDerivedNativeTargetRecord,
};
use super::operational_loader::VerifiedSourceClosureInput;

pub(super) use source_candidate_inspection::SourceCandidateInspection;

pub struct SourceClosureMaterializer;

pub(in crate::source_closure) struct PreparedArtifacts {
    pub(in crate::source_closure) source: SourceClosureArtifact,
    pub(in crate::source_closure) branches: BranchCatalogArtifact,
    pub(in crate::source_closure) actions: ActionOriginsArtifact,
    pub(in crate::source_closure) leaf: LeafManifestArtifact,
    native_target: SourceDerivedNativeTargetRecord,
    context_menu: context_menu_manifest::ContextMenuTargetManifest,
}

impl PreparedArtifacts {
    fn validate_memberships(
        &self,
        context: &semantic::ValidationContext,
    ) -> Result<semantic::ValidatedMembership, String> {
        let source_bytes = self.source.publication_bytes()?;
        self.leaf.canonical_binding.validate_with_context(
            &self.source,
            &self.branches,
            &source_bytes,
            context,
        )
    }
}

impl SourceClosureMaterializer {
    pub fn materialize(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        artifact_dir: &Path,
    ) -> Result<PathBuf, String> {
        Self::materialize_inner(
            verified,
            katana_root,
            artifact_dir,
            EvidenceCapture::FixedGit,
        )
    }

    #[cfg(test)]
    pub(super) fn materialize_partial_fixture(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        artifact_dir: &Path,
    ) -> Result<PreparedArtifacts, String> {
        publication::ensure_outputs_absent(artifact_dir)?;
        let context = semantic::ValidationContext::new()?;
        preparation::prepare(
            verified,
            katana_root,
            EvidenceCapture::PartialFixture,
            &context,
        )
    }

    pub(super) fn stage_for_collection(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        staging_dir: &Path,
    ) -> Result<PathBuf, String> {
        publication::ensure_outputs_absent(staging_dir)?;
        let context = semantic::ValidationContext::new()?;
        let prepared =
            preparation::prepare(verified, katana_root, EvidenceCapture::FixedGit, &context)?;
        let validated = prepared.validate_memberships(&context)?;
        publication::write_collection_artifacts(staging_dir, &prepared, &validated, &context)
    }

    pub(super) fn inspect_memberships(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<semantic::CanonicalMembershipEvidence, String> {
        let context = semantic::ValidationContext::new()?;
        let prepared =
            preparation::prepare(verified, katana_root, EvidenceCapture::FixedGit, &context)?;
        Self::inspect_prepared_memberships(prepared, &context)
    }

    pub(super) fn inspect_source_candidates(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<SourceCandidateInspection, String> {
        let context = semantic::ValidationContext::new()?;
        let prepared =
            preparation::prepare(verified, katana_root, EvidenceCapture::FixedGit, &context)?;
        prepared.validate_memberships(&context)?;
        SourceCandidateInspection::new(
            prepared.leaf.canonical_binding.structured,
            &prepared.branches.branches,
            &prepared.source,
            &context,
        )
    }

    pub(super) fn inspect_search_mapping(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<super::generic_interaction_mapping::ReviewedSearchMapping, String> {
        let context = semantic::ValidationContext::new()?;
        let prepared =
            preparation::prepare(verified, katana_root, EvidenceCapture::FixedGit, &context)?;
        prepared.validate_memberships(&context)?;
        let binding = &prepared.leaf.canonical_binding;
        let source_bytes = prepared.source.publication_bytes()?;
        let sources = binding.branch_scopes.validated_source_bytes(
            &prepared.source,
            &source_bytes,
            &prepared.branches,
        )?;
        super::generic_interaction_mapping::inspect_reviewed_search(
            binding,
            &prepared.branches,
            &prepared.actions,
            &sources,
        )
    }

    pub(super) fn inspect_text_edit_mapping(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
    ) -> Result<
        super::generic_interaction_mapping::reviewed_text_edit::ReviewedTextEditMapping,
        String,
    > {
        let context = semantic::ValidationContext::new()?;
        let prepared =
            preparation::prepare(verified, katana_root, EvidenceCapture::FixedGit, &context)?;
        prepared.validate_memberships(&context)?;
        let binding = &prepared.leaf.canonical_binding;
        let source_bytes = prepared.source.publication_bytes()?;
        let sources = binding.branch_scopes.validated_source_bytes(
            &prepared.source,
            &source_bytes,
            &prepared.branches,
        )?;
        super::generic_interaction_mapping::reviewed_text_edit::inspect_reviewed_text_edit(
            binding,
            &prepared.branches,
            &prepared.actions,
            &sources,
        )
    }

    fn inspect_prepared_memberships(
        prepared: PreparedArtifacts,
        context: &semantic::ValidationContext,
    ) -> Result<semantic::CanonicalMembershipEvidence, String> {
        prepared.validate_memberships(context)?;
        Ok(prepared.leaf.canonical_binding.semantic_memberships)
    }

    fn materialize_inner(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        artifact_dir: &Path,
        capture: EvidenceCapture,
    ) -> Result<PathBuf, String> {
        publication::ensure_outputs_absent(artifact_dir)?;
        let context = semantic::ValidationContext::new()?;
        let prepared = preparation::prepare(verified, katana_root, capture, &context)?;
        let validated = prepared.validate_memberships(&context)?;
        publication::write_artifacts(artifact_dir, &prepared, &validated, &context)
    }

    #[cfg(test)]
    pub(super) fn publish_noncanonical_transaction_for_test(
        paths: &PublicationPaths<'_>,
    ) -> Result<(), String> {
        publication::rename::publish_transaction(paths)
    }
}
