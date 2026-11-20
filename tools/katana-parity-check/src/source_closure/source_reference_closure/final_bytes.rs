use super::{ValidatedReferenceClosure, canonical_bytes, hash, model::ValidationOrigin};
use crate::source_closure::{
    canonical_leaf_binding::CanonicalLeafBindingEvidence, fingerprint::sha256_hex,
    model::LeafManifestArtifact,
};

pub(in crate::source_closure) struct ValidatedSourceBytes {
    source: String,
    branches: String,
    leaf: String,
    binding: String,
    provided_sdk: bool,
}

impl ValidatedReferenceClosure {
    pub(in crate::source_closure) fn require_binding_bytes(
        &self,
        source: &[u8],
        branches: &[u8],
        binding: &[u8],
    ) -> Result<(), String> {
        let decoded: CanonicalLeafBindingEvidence =
            serde_json::from_slice(binding).map_err(|e| e.to_string())?;
        if serde_json::to_vec(&decoded).map_err(|e| e.to_string())? != binding {
            return Err("binding bytes are not canonical exact bytes".into());
        }
        self.require_bytes(source, branches, &decoded)
    }

    pub(in crate::source_closure) fn bind_final_leaf(
        &self,
        source: &[u8],
        branches: &[u8],
        leaf: &[u8],
    ) -> Result<ValidatedSourceBytes, String> {
        self.require_family()?;
        let decoded: LeafManifestArtifact =
            serde_json::from_slice(leaf).map_err(|e| e.to_string())?;
        if canonical_bytes(&decoded).map_err(|e| e.to_string())? != leaf {
            return Err("leaf bytes are not publication-canonical".into());
        }
        let binding = serde_json::to_vec(&decoded.canonical_binding).map_err(|e| e.to_string())?;
        self.require_binding_bytes(source, branches, &binding)?;
        Ok(ValidatedSourceBytes {
            source: sha256_hex(source),
            branches: sha256_hex(branches),
            leaf: sha256_hex(leaf),
            binding: hash(&decoded.canonical_binding).map_err(|e| e.to_string())?,
            provided_sdk: self.origin == ValidationOrigin::ProvidedSdk,
        })
    }
}

impl ValidatedSourceBytes {
    pub(in crate::source_closure) fn require_sdk(&self) -> Result<(), String> {
        if !self.provided_sdk {
            return Err("final source bytes require provided SDK revalidation".into());
        }
        Ok(())
    }

    pub(in crate::source_closure) fn verify(
        &self,
        source: &[u8],
        branches: &[u8],
        leaf: &[u8],
    ) -> Result<(), String> {
        if self.source != sha256_hex(source)
            || self.branches != sha256_hex(branches)
            || self.leaf != sha256_hex(leaf)
        {
            return Err("final source/branch/leaf bytes drifted after validation".into());
        }
        let decoded: LeafManifestArtifact =
            serde_json::from_slice(leaf).map_err(|e| e.to_string())?;
        if self.binding != hash(&decoded.canonical_binding).map_err(|e| e.to_string())? {
            return Err("final canonical binding bytes drifted after validation".into());
        }
        Ok(())
    }
}
