use crate::source_closure::{
    fixed_reference::SdkSourceRoot, operational_input::SourceClosureInput,
    requirement_reference_catalog::semantic_membership::canonical as semantic,
};
use std::path::Path;

use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::BranchScopeEvidence,
    scan_state::ScanState,
    source_anchor_binding::SourceAnchorEvidence,
};

pub(super) enum EvidenceCapture {
    FixedGit,
    #[cfg(test)]
    PartialFixture,
}

pub(super) struct CaptureInputs<'a> {
    pub(super) source: &'a SourceClosureArtifact,
    pub(super) source_bytes: &'a [u8],
    pub(super) branches: &'a BranchCatalogArtifact,
    pub(super) input: &'a SourceClosureInput,
    pub(super) archive: Option<&'a [u8]>,
}

impl EvidenceCapture {
    pub(super) fn capture(
        self,
        inputs: CaptureInputs<'_>,
        state: &ScanState,
        katana_root: &Path,
        context: &semantic::ValidationContext,
    ) -> Result<CapturedEvidence, String> {
        match self {
            Self::FixedGit => capture_fixed_git(inputs, state, katana_root, context),
            #[cfg(test)]
            Self::PartialFixture => Ok((
                SourceAnchorEvidence::NotCaptured {
                    reason: "partial source-closure unit fixture".into(),
                },
                BranchScopeEvidence::NotCaptured {
                    reason: "partial source-closure unit fixture".into(),
                },
                semantic::CanonicalMembershipEvidence::NotCaptured {
                    reason: "partial source-closure unit fixture".into(),
                },
            )),
        }
    }
}

type CapturedEvidence = (
    SourceAnchorEvidence,
    BranchScopeEvidence,
    semantic::CanonicalMembershipEvidence,
);

fn capture_fixed_git(
    inputs: CaptureInputs<'_>,
    state: &ScanState,
    katana_root: &Path,
    context: &semantic::ValidationContext,
) -> Result<CapturedEvidence, String> {
    let CaptureInputs {
        source,
        source_bytes,
        branches,
        input,
        archive,
    } = inputs;
    let anchors = SourceAnchorEvidence::capture(source, source_bytes, katana_root)?;
    let scopes = BranchScopeEvidence::capture(source, source_bytes, branches, state, katana_root)?;
    let mut branch_bytes =
        serde_json::to_vec_pretty(branches).map_err(|error| error.to_string())?;
    branch_bytes.push(b'\n');
    let sdk = SdkSourceRoot::open(katana_root)?;
    let raw = semantic::capture_raw(
        &semantic::CurrentSourceContext {
            source,
            source_bytes,
            branches,
            branch_bytes: &branch_bytes,
            anchors: &anchors,
            scopes: &scopes,
            capture_input: Some(input),
        },
        semantic::SdkInputs { sdk: &sdk, archive },
        context,
    )?;
    Ok((anchors, scopes, semantic::assemble(raw, context)?))
}
