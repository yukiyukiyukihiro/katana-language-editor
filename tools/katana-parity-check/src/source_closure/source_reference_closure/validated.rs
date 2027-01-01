use std::collections::BTreeSet;

use super::model::SourceDisposition;
use super::{InvalidEvidence, ReferenceClosureCapture, ValidatedReferenceClosure, hash};
use crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence;

impl ValidatedReferenceClosure {
    pub(in crate::source_closure) fn require_branch_relations(
        &self,
        binding: &CanonicalLeafBindingEvidence,
    ) -> Result<(), String> {
        self.require_binding(binding)?;
        self.branch_links.require(binding)
    }

    pub(in crate::source_closure) fn require_family(&self) -> Result<(), String> {
        if self.value.schema != super::SCHEMA {
            return Err("v2 all-six source family evidence is required".into());
        }
        super::family::stored(&self.value).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub(in crate::source_closure) fn require_sdk(&self) -> Result<(), String> {
        self.require_family()?;
        if self.origin != super::model::ValidationOrigin::ProvidedSdk {
            return Err("source family was not revalidated with the provided SDK".into());
        }
        Ok(())
    }

    pub(in crate::source_closure) fn capture(&self) -> ReferenceClosureCapture {
        ReferenceClosureCapture::Captured(Box::new(self.value.clone()))
    }

    pub(in crate::source_closure) fn bind(
        mut self,
        binding: &CanonicalLeafBindingEvidence,
    ) -> Result<Self, String> {
        self.compare(binding)?;
        self.binding_identity = Some(hash(binding).map_err(|e| e.to_string())?);
        Ok(self)
    }

    fn compare(&self, binding: &CanonicalLeafBindingEvidence) -> Result<(), String> {
        let ReferenceClosureCapture::Captured(stored) = &binding.reference_closure else {
            return Err("source reference closure was not captured".into());
        };
        if hash(&self.value).map_err(|e| e.to_string())?
            != hash(stored).map_err(|e| e.to_string())?
        {
            return Err(InvalidEvidence::Stored(
                "reference closure differs from reconstruction".into(),
            )
            .to_string());
        }
        Ok(())
    }

    pub(in crate::source_closure) fn require_binding(
        &self,
        binding: &CanonicalLeafBindingEvidence,
    ) -> Result<(), String> {
        self.compare(binding)?;
        if self.binding_identity.as_ref() != Some(&hash(binding).map_err(|e| e.to_string())?) {
            return Err("validated source reference differs from final canonical binding".into());
        }
        Ok(())
    }

    pub(in crate::source_closure) fn require_bytes(
        &self,
        source: &[u8],
        branches: &[u8],
        binding: &CanonicalLeafBindingEvidence,
    ) -> Result<(), String> {
        self.require_binding(binding)?;
        let parent = &self.value.parents;
        if parent.source_sha256 != crate::source_closure::fingerprint::sha256_hex(source)
            || parent.branches_sha256 != crate::source_closure::fingerprint::sha256_hex(branches)
        {
            return Err("validated source reference differs from source/branch bytes".into());
        }
        Ok(())
    }

    pub(in crate::source_closure) fn residuals(&self) -> BTreeSet<String> {
        self.value
            .records
            .iter()
            .filter(|row| matches!(row.disposition, SourceDisposition::Open { .. }))
            .map(|row| {
                format!(
                    "reference:{}:{}:{}",
                    row.key.requirement_id, row.key.short_reference, row.key.source_path
                )
            })
            .collect()
    }
}
