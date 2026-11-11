use std::path::PathBuf;

use super::support::{inventory, same};
use super::{CanonicalLeafBindingEvidence, SOURCE_ANALYSIS_REVISION};
use crate::source_closure::artifact_model::{BranchCatalogArtifact, SourceClosureArtifact};
use crate::source_closure::requirement_binding::RequirementBindingResult;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
use crate::source_closure::source_requirement_alias_ledger::REQUIREMENTS;
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

impl CanonicalLeafBindingEvidence {
    pub(crate) fn verify_runtime_requirements() -> Result<(), String> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/v0-1-0-editor-requirements.md");
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("failed to read checked-in requirements: {error}"))?;
        if bytes == REQUIREMENTS.as_bytes() {
            Ok(())
        } else {
            Err("checked-in requirements differ from checker input".into())
        }
    }

    #[cfg(test)]
    pub(crate) fn validate(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
    ) -> Result<(), String> {
        let source_closure_bytes = source.publication_bytes()?;
        self.validate_with_source_closure_bytes(source, branches, &source_closure_bytes)
    }

    #[cfg(test)]
    pub(in crate::source_closure) fn validate_with_source_closure_bytes(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        source_closure_bytes: &[u8],
    ) -> Result<(), String> {
        self.check_revision()?;
        let context = semantic::ValidationContext::new()?;
        self.validate_with_context(source, branches, source_closure_bytes, &context)
            .map(|_| ())
    }

    pub(in crate::source_closure) fn check_revision(&self) -> Result<(), String> {
        if self.source_analysis_revision != SOURCE_ANALYSIS_REVISION {
            return Err(format!(
                "unsupported source analysis revision: {}",
                self.source_analysis_revision
            ));
        }
        Ok(())
    }

    pub(in crate::source_closure) fn validate_with_context(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        source_closure_bytes: &[u8],
        context: &semantic::ValidationContext,
    ) -> Result<semantic::ValidatedMembership, String> {
        self.validate_source_and_scopes(source, branches, source_closure_bytes)?;
        self.validate_inventory_and_bindings(source, branches)?;
        self.validate_structured_candidates(source, branches)?;
        self.validate_semantic_memberships(source, branches, source_closure_bytes, context)
    }

    fn validate_source_and_scopes(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        source_closure_bytes: &[u8],
    ) -> Result<(), String> {
        self.check_revision()?;
        self.source_anchors.validate(source, source_closure_bytes)?;
        self.branch_scopes
            .validate(source, source_closure_bytes, branches)
    }

    fn validate_inventory_and_bindings(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
    ) -> Result<(), String> {
        let expected_inventory = inventory(source)?;
        same("inventory", &expected_inventory, &self.inventory)?;
        let expected_t2 =
            RequirementBindingResult::build(&self.inventory.entries(), source, branches)?;
        same("T2 requirement binding", &expected_t2, &self.t2)?;
        self.t2.validate_fingerprint()?;
        RequirementBindingResult::ensure_same_root(&source.root, &self.t3.root)?;
        if self.t3.requirement_binding_fingerprint != self.t2.fingerprint {
            return Err("T3 requirement binding parent fingerprint mismatch".into());
        }
        self.t3.validate_fingerprint()?;
        self.t3.validate_branch_span_precision()
    }

    fn validate_structured_candidates(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
    ) -> Result<(), String> {
        let expected = StructuredLeafCandidatesReport::build(source, branches, &self.t2, &self.t3)?;
        same("structured leaf candidates", &expected, &self.structured)
    }

    fn validate_semantic_memberships(
        &self,
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
        source_closure_bytes: &[u8],
        context: &semantic::ValidationContext,
    ) -> Result<semantic::ValidatedMembership, String> {
        let mut branch_bytes =
            serde_json::to_vec_pretty(branches).map_err(|error| error.to_string())?;
        branch_bytes.push(b'\n');
        semantic::validate_embedded(
            &semantic::CurrentSourceContext {
                source,
                source_bytes: source_closure_bytes,
                branches,
                branch_bytes: &branch_bytes,
                anchors: &self.source_anchors,
                scopes: &self.branch_scopes,
                capture_input: None,
            },
            &self.semantic_memberships,
            context,
        )
    }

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
        self.validate_with_context(source, branches, source_bytes, context)?;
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
