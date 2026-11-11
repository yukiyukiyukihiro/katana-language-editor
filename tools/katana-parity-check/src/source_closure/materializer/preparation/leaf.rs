use super::super::evidence::{CaptureInputs, EvidenceCapture};
use super::{
    ActualReferenceBinding, BranchCatalogArtifact, CanonicalLeafBindingEvidence, ScanState,
    SourceClosureArtifact, semantic,
};
use crate::source_closure::model::LeafManifestArtifact;

pub(super) struct PreparedLeaf {
    pub(super) source: SourceClosureArtifact,
    pub(super) leaf: LeafManifestArtifact,
}

pub(super) struct LeafCaptureContext<'a, 'verified> {
    pub(super) branches: &'a BranchCatalogArtifact,
    pub(super) state: &'a ScanState,
    pub(super) capture: EvidenceCapture,
    pub(super) binding: &'a ActualReferenceBinding<'verified>,
    pub(super) context: &'a semantic::ValidationContext,
}

pub(super) fn build_leaf_manifest(
    source: SourceClosureArtifact,
    inputs: LeafCaptureContext<'_, '_>,
) -> Result<PreparedLeaf, String> {
    let source_bytes = source.publication_bytes()?;
    let (anchors, scopes, memberships) = inputs.capture.capture(
        CaptureInputs {
            source: &source,
            branches: inputs.branches,
            source_bytes: &source_bytes,
            input: inputs.binding.input(),
            archive: inputs.binding.captured_external_ui_archive(),
        },
        inputs.state,
        inputs.binding.katana_root(),
        inputs.context,
    )?;
    let canonical_binding = CanonicalLeafBindingEvidence::build_with_evidence(
        &source,
        inputs.branches,
        inputs.state,
        anchors,
        scopes,
        memberships,
    )?;
    let leaf = LeafManifestArtifact {
        root: source.root.clone(),
        leafs: canonical_binding.project_leafs(inputs.branches)?,
        canonical_binding,
    };
    Ok(PreparedLeaf { source, leaf })
}
