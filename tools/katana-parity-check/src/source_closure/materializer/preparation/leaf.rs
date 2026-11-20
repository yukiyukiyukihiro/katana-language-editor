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
    #[cfg(test)]
    let partial = matches!(&inputs.capture, EvidenceCapture::PartialFixture);
    let (anchors, scopes, memberships) = capture_evidence(
        &source,
        &source_bytes,
        inputs.capture,
        inputs.branches,
        inputs.state,
        inputs.binding,
        inputs.context,
    )?;
    let canonical_binding = bind_evidence(
        &source,
        inputs.branches,
        inputs.state,
        (anchors, scopes, memberships),
        inputs.binding.sdk(),
        #[cfg(test)]
        partial,
    )?;
    assemble_leaf(source, inputs.branches, canonical_binding)
}

fn assemble_leaf(
    source: SourceClosureArtifact,
    branches: &BranchCatalogArtifact,
    canonical_binding: CanonicalLeafBindingEvidence,
) -> Result<PreparedLeaf, String> {
    let leaf = LeafManifestArtifact {
        root: source.root.clone(),
        leafs: canonical_binding.project_leafs(branches)?,
        canonical_binding,
    };
    Ok(PreparedLeaf { source, leaf })
}

type CapturedLeafEvidence = (
    crate::source_closure::source_anchor_binding::SourceAnchorEvidence,
    crate::source_closure::branch_catalog::BranchScopeEvidence,
    semantic::CanonicalMembershipEvidence,
);
fn capture_evidence(
    source: &SourceClosureArtifact,
    bytes: &[u8],
    capture: EvidenceCapture,
    branches: &BranchCatalogArtifact,
    state: &ScanState,
    binding: &ActualReferenceBinding<'_>,
    context: &semantic::ValidationContext,
) -> Result<CapturedLeafEvidence, String> {
    capture.capture(
        CaptureInputs {
            source,
            source_bytes: bytes,
            branches,
            input: binding.input(),
            archive: binding.captured_external_ui_archive(),
        },
        state,
        binding.katana_root(),
        context,
    )
}

fn bind_evidence(
    source: &SourceClosureArtifact,
    branches: &BranchCatalogArtifact,
    state: &ScanState,
    evidence: CapturedLeafEvidence,
    sdk: &crate::source_closure::fixed_reference::SdkSourceRoot,
    #[cfg(test)] partial: bool,
) -> Result<CanonicalLeafBindingEvidence, String> {
    let (anchors, scopes, memberships) = evidence;
    #[cfg(test)]
    if partial {
        return CanonicalLeafBindingEvidence::build_partial_with_evidence(
            source,
            branches,
            state,
            anchors,
            scopes,
            memberships,
        );
    }
    CanonicalLeafBindingEvidence::build_with_evidence(
        source,
        branches,
        state,
        anchors,
        scopes,
        memberships,
        sdk,
    )
}
