use super::{CanonicalMembershipEvidence, ValidatedMembership, identity};
use crate::source_closure::fingerprint::sha256_hex;

pub(in crate::source_closure) struct SemanticPublicationProof {
    bytes: PreparedBytesIdentity,
}
impl SemanticPublicationProof {
    pub(in crate::source_closure) fn issue(
        validated: &ValidatedMembership,
        evidence: &CanonicalMembershipEvidence,
        source: &[u8],
        branches: &[u8],
        leaf: &[u8],
    ) -> Result<Self, String> {
        let manifest = read_checked_manifest(evidence, source, branches, leaf)?;
        validated.require_publication(&manifest.canonical_binding.semantic_memberships)?;
        Ok(Self {
            bytes: PreparedBytesIdentity::capture(source, branches, leaf),
        })
    }
    pub(in crate::source_closure) fn verify_bytes(
        &self,
        source: &[u8],
        branches: &[u8],
        leaf: &[u8],
    ) -> Result<(), String> {
        self.bytes.verify(source, branches, leaf)
    }
}

pub(in crate::source_closure) struct SemanticCollectionProof {
    bytes: PreparedBytesIdentity,
}

impl SemanticCollectionProof {
    pub(in crate::source_closure) fn issue(
        validated: &ValidatedMembership,
        evidence: &CanonicalMembershipEvidence,
        source: &[u8],
        branches: &[u8],
        leaf: &[u8],
    ) -> Result<Self, String> {
        let manifest = read_checked_manifest(evidence, source, branches, leaf)?;
        validated.require_collection_ready(&manifest.canonical_binding.semantic_memberships)?;
        Ok(Self {
            bytes: PreparedBytesIdentity::capture(source, branches, leaf),
        })
    }

    pub(in crate::source_closure) fn verify_bytes(
        &self,
        source: &[u8],
        branches: &[u8],
        leaf: &[u8],
    ) -> Result<(), String> {
        self.bytes.verify(source, branches, leaf)
    }
}

fn read_checked_manifest(
    evidence: &CanonicalMembershipEvidence,
    source: &[u8],
    branches: &[u8],
    leaf: &[u8],
) -> Result<crate::source_closure::artifact_model::LeafManifestArtifact, String> {
    let manifest: crate::source_closure::artifact_model::LeafManifestArtifact =
        serde_json::from_slice(leaf).map_err(|e| format!("publication leaf bytes invalid: {e}"))?;
    identity::same(
        "publication final membership",
        evidence,
        &manifest.canonical_binding.semantic_memberships,
    )?;
    manifest.canonical_binding.check_revision()?;
    if let CanonicalMembershipEvidence::Captured { catalog } = evidence
        && (catalog.source_closure_sha256 != sha256_hex(source)
            || catalog.branch_catalog_sha256 != sha256_hex(branches))
    {
        return Err("semantic publication validated source/branch identity mismatch".into());
    }
    Ok(manifest)
}

struct PreparedBytesIdentity {
    source: String,
    branches: String,
    leaf: String,
}
impl PreparedBytesIdentity {
    fn capture(source: &[u8], branches: &[u8], leaf: &[u8]) -> Self {
        Self {
            source: sha256_hex(source),
            branches: sha256_hex(branches),
            leaf: sha256_hex(leaf),
        }
    }
    fn verify(&self, source: &[u8], branches: &[u8], leaf: &[u8]) -> Result<(), String> {
        if self.source != sha256_hex(source)
            || self.branches != sha256_hex(branches)
            || self.leaf != sha256_hex(leaf)
        {
            return Err(
                "semantic publication proof differs from prepared source/branch/leaf bytes".into(),
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod byte_identity_tests {
    use super::PreparedBytesIdentity;
    #[test]
    fn prepared_byte_identity_rejects_each_postcheck_mutation_without_minting_eligibility()
    -> Result<(), String> {
        let identity = PreparedBytesIdentity::capture(b"source", b"branches", b"leaf");
        identity.verify(b"source", b"branches", b"leaf")?;
        for (source, branches, leaf) in [
            (
                b"changed".as_slice(),
                b"branches".as_slice(),
                b"leaf".as_slice(),
            ),
            (
                b"source".as_slice(),
                b"changed".as_slice(),
                b"leaf".as_slice(),
            ),
            (
                b"source".as_slice(),
                b"branches".as_slice(),
                b"changed".as_slice(),
            ),
        ] {
            assert!(identity.verify(source, branches, leaf).is_err());
        }
        Ok(())
    }
}
