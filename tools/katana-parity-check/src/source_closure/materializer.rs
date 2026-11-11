use super::requirement_reference_catalog::semantic_membership::canonical as semantic;
mod evidence;
mod preparation;
pub(crate) mod publication;
mod scan;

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

pub struct SourceClosureMaterializer;

pub(in crate::source_closure) struct PreparedArtifacts {
    pub(in crate::source_closure) source: SourceClosureArtifact,
    pub(in crate::source_closure) branches: BranchCatalogArtifact,
    pub(in crate::source_closure) actions: ActionOriginsArtifact,
    pub(in crate::source_closure) leaf: LeafManifestArtifact,
    native_target: SourceDerivedNativeTargetRecord,
    context_menu: context_menu_manifest::ContextMenuTargetManifest,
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

    fn materialize_inner(
        verified: &VerifiedSourceClosureInput,
        katana_root: &Path,
        artifact_dir: &Path,
        capture: EvidenceCapture,
    ) -> Result<PathBuf, String> {
        publication::ensure_outputs_absent(artifact_dir)?;
        let context = semantic::ValidationContext::new()?;
        let prepared = preparation::prepare(verified, katana_root, capture, &context)?;
        let source_bytes = prepared.source.publication_bytes()?;
        let validated = prepared.leaf.canonical_binding.validate_with_context(
            &prepared.source,
            &prepared.branches,
            &source_bytes,
            &context,
        )?;
        publication::write_artifacts(artifact_dir, &prepared, &validated, &context)
    }

    #[cfg(test)]
    pub(super) fn publish_noncanonical_transaction_for_test(
        paths: &PublicationPaths<'_>,
    ) -> Result<(), String> {
        publication::rename::publish_transaction(paths)
    }
}
