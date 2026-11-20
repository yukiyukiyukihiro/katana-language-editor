use super::ValidatedMembership;
use crate::source_closure::{
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    source_reference_closure::ValidatedReferenceClosure,
};

impl ValidatedMembership {
    pub(in crate::source_closure) fn source_completeness_errors(
        &self,
        source: &[u8],
        branches: &crate::source_closure::artifact_model::BranchCatalogArtifact,
        binding: &CanonicalLeafBindingEvidence,
    ) -> Result<Vec<String>, String> {
        self.require_identity(&binding.semantic_memberships)?;
        let bytes = crate::source_closure::source_reference_closure::canonical_bytes(branches)
            .map_err(|e| e.to_string())?;
        let reference = match self.source_reference() {
            Ok(reference) => reference,
            Err(error) => return Err(binding.source_completeness_failure(error)),
        };
        reference.require_bytes(source, &bytes, binding)?;
        binding.source_completeness_with_reference(reference)
    }

    pub(in crate::source_closure) fn bind_reference(
        mut self,
        reference: ValidatedReferenceClosure,
    ) -> Self {
        self.reference = Some(reference);
        self
    }

    pub(in crate::source_closure) fn source_reference(
        &self,
    ) -> Result<&ValidatedReferenceClosure, String> {
        self.reference
            .as_ref()
            .ok_or_else(|| "source reference closure was not validated".into())
    }

    pub(in crate::source_closure) fn require_source_bytes(
        &self,
        source: &[u8],
        branches: &[u8],
        binding: &CanonicalLeafBindingEvidence,
    ) -> Result<(), String> {
        self.require_identity(&binding.semantic_memberships)?;
        let reference = self.source_reference()?;
        reference.require_bytes(source, branches, binding)?;
        let errors = binding.source_completeness_with_reference(reference)?;
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors.join("; "))
        }
    }
}

#[cfg(test)]
#[path = "source_binding_tests.rs"]
mod tests;
