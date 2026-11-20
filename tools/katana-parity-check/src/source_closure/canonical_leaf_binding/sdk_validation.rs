use super::{CanonicalLeafBindingEvidence, semantic};
use crate::source_closure::artifact_model::{BranchCatalogArtifact, SourceClosureArtifact};

impl CanonicalLeafBindingEvidence {
    #[cfg(test)]
    pub(in crate::source_closure) fn validate_sdk_authenticated(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        source_bytes: &[u8],
        sdk: &crate::source_closure::fixed_reference::SdkSourceRoot,
    ) -> Result<(), String> {
        self.check_revision()?;
        let context = semantic::ValidationContext::new()?;
        self.validate_sdk_with_context(source, branches, source_bytes, sdk, &context)
            .map(|_| ())
    }

    pub(in crate::source_closure) fn validate_sdk_with_context(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        source_bytes: &[u8],
        sdk: &crate::source_closure::fixed_reference::SdkSourceRoot,
        context: &semantic::ValidationContext,
    ) -> Result<semantic::ValidatedMembership, String> {
        self.check_revision()?;
        self.source_anchors
            .validate_sdk_authenticated(source, source_bytes, sdk)?;
        self.branch_scopes
            .validate_sdk_authenticated(source, source_bytes, branches, sdk)?;
        let validated = self.validate_with_context(source, branches, source_bytes, context)?;
        self.validate_sdk_memberships(source, branches, source_bytes, sdk, context)?;
        let reference = self.validate_reference_sdk(source, branches, source_bytes, sdk)?;
        reference.require_sdk()?;
        Ok(validated.bind_reference(reference))
    }

    fn validate_sdk_memberships(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        source_bytes: &[u8],
        sdk: &crate::source_closure::fixed_reference::SdkSourceRoot,
        context: &semantic::ValidationContext,
    ) -> Result<semantic::ValidatedMembership, String> {
        let mut branch_bytes =
            serde_json::to_vec_pretty(branches).map_err(|error| error.to_string())?;
        branch_bytes.push(b'\n');
        semantic::validate_sdk(
            &semantic::CurrentSourceContext {
                source,
                source_bytes,
                branches,
                branch_bytes: &branch_bytes,
                anchors: &self.source_anchors,
                scopes: &self.branch_scopes,
                capture_input: None,
            },
            &self.semantic_memberships,
            semantic::SdkInputs { sdk, archive: None },
            context,
        )
    }
}
