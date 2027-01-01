use super::CanonicalLeafBindingEvidence;
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    fixed_reference::SdkSourceRoot,
    source_reference_closure::{self, ReferenceClosureCapture, ValidatedReferenceClosure},
};

impl CanonicalLeafBindingEvidence {
    pub(super) fn capture_reference_sdk(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        bytes: &[u8],
        sdk: &SdkSourceRoot,
    ) -> Result<ReferenceClosureCapture, String> {
        self.with_reference_parents(source, branches, bytes, |parents| {
            source_reference_closure::capture_sdk(parents, sdk)
                .map(|value| value.capture())
                .map_err(|error| error.to_string())
        })
    }

    pub(super) fn validate_reference(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        bytes: &[u8],
    ) -> Result<Option<ValidatedReferenceClosure>, String> {
        match &self.reference_closure {
            ReferenceClosureCapture::Captured(stored) => {
                self.with_reference_parents(source, branches, bytes, |parents| {
                    source_reference_closure::validate_embedded(parents, stored)
                        .map_err(|error| error.to_string())?
                        .bind(self)
                        .map(Some)
                })
            }
            ReferenceClosureCapture::NotCaptured { reason } => {
                self.validate_partial_reference(reason)?;
                Ok(None)
            }
        }
    }

    pub(super) fn validate_reference_sdk(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        bytes: &[u8],
        sdk: &SdkSourceRoot,
    ) -> Result<ValidatedReferenceClosure, String> {
        let ReferenceClosureCapture::Captured(stored) = &self.reference_closure else {
            return Err("full SDK entry requires all-six family Captured evidence".into());
        };
        self.with_reference_parents(source, branches, bytes, |parents| {
            source_reference_closure::validate_sdk(parents, stored, sdk)
                .map_err(|error| error.to_string())?
                .bind(self)
        })
    }

    fn validate_partial_reference(&self, reason: &str) -> Result<(), String> {
        if reason.trim().is_empty() {
            return Err("not_captured source reference closure requires a reason".into());
        }
        if self.branch_scopes.is_captured()
            && matches!(
                self.semantic_memberships,
                super::semantic::CanonicalMembershipEvidence::Captured { .. }
            )
        {
            return Err("source reference closure was not captured for captured parents".into());
        }
        Ok(())
    }
}
