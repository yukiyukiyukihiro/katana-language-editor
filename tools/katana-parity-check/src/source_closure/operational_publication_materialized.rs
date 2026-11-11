use std::path::{Path, PathBuf};

use super::operational_publication_copy::copy_tree;
use super::operational_publication_fingerprint::evidence_tree_fingerprint_for;
use super::root_model::SOURCE_CLOSURE_ARTIFACT;

const MATERIALIZED_DIRECTORY: &str = "materialized";
const PUBLISHED_ARTIFACT_DIRECTORY: &str = "artifacts";

pub(super) fn copy_verified_materialized_artifacts(
    staging: &Path,
    publication: &Path,
) -> Result<String, String> {
    let source = materialized_artifact_dir(staging)?;
    let source_fingerprint = evidence_tree_fingerprint_for(&source)?;
    let destination = publication.join(PUBLISHED_ARTIFACT_DIRECTORY);
    copy_tree(&source, &destination)?;
    let destination_fingerprint = evidence_tree_fingerprint_for(&destination)?;
    if source_fingerprint != destination_fingerprint {
        return Err("published materialized artifacts do not match staging".to_string());
    }
    Ok(source_fingerprint)
}

pub(super) fn verify_published_materialized_artifacts(
    staging: &Path,
    publication: &Path,
) -> Result<(), String> {
    let source = materialized_artifact_dir(staging)?;
    let source_fingerprint = evidence_tree_fingerprint_for(&source)?;
    let destination = publication.join(PUBLISHED_ARTIFACT_DIRECTORY);
    let destination_fingerprint = evidence_tree_fingerprint_for(&destination)?;
    if source_fingerprint != destination_fingerprint {
        return Err("canonical materialized artifacts do not match staging".to_string());
    }
    Ok(())
}

fn materialized_artifact_dir(staging: &Path) -> Result<PathBuf, String> {
    let directory = staging.join(MATERIALIZED_DIRECTORY);
    if !directory.join(SOURCE_CLOSURE_ARTIFACT).is_file() {
        return Err(format!(
            "materialized source-closure artifact is required before publication: {}",
            directory.join(SOURCE_CLOSURE_ARTIFACT).display()
        ));
    }
    Ok(directory)
}

use super::artifact_model::{BranchCatalogArtifact, LeafManifestArtifact, SourceClosureArtifact};
use super::operational_input::SourceClosureInput;
use super::requirement_reference_catalog::semantic_membership::canonical as semantic;

/* WHY: bytes一致だけで公開を許可しないため、snapshotとCanonical wrapperが取得する認証proofを分離する。 */
pub(super) struct MaterializedSnapshot {
    source: Vec<u8>,
    branches: Vec<u8>,
    leaf: Vec<u8>,
}
impl MaterializedSnapshot {
    pub(super) fn read(directory: &Path) -> Result<Self, String> {
        let read = |name: &str| -> Result<Vec<u8>, String> {
            let path = directory.join(name);
            let metadata = std::fs::symlink_metadata(&path).map_err(|e| {
                format!(
                    "semantic materialized artifact missing {}: {e}",
                    path.display()
                )
            })?;
            if !metadata.is_file() || metadata.file_type().is_symlink() {
                return Err("semantic materialized artifact must be a regular file".into());
            }
            std::fs::read(path).map_err(|e| e.to_string())
        };
        Ok(Self {
            source: read("source-closure.json")?,
            branches: read("branch-catalog.json")?,
            leaf: read("leaf-manifest.json")?,
        })
    }
    pub(super) fn check_semantic(
        &self,
        original: &SourceClosureInput,
        context: &semantic::ValidationContext,
    ) -> Result<semantic::SemanticPublicationProof, String> {
        let leaf: LeafManifestArtifact = serde_json::from_slice(&self.leaf)
            .map_err(|e| format!("semantic materialized leaf: {e}"))?;
        leaf.canonical_binding.check_revision()?;
        let source: SourceClosureArtifact = serde_json::from_slice(&self.source)
            .map_err(|e| format!("semantic materialized source: {e}"))?;
        let branches: BranchCatalogArtifact = serde_json::from_slice(&self.branches)
            .map_err(|e| format!("semantic materialized branches: {e}"))?;
        let validated = leaf.canonical_binding.validate_with_context(
            &source,
            &branches,
            &self.source,
            context,
        )?;
        validated.require_publication(&leaf.canonical_binding.semantic_memberships)?;
        semantic::validate_original_input(
            &leaf.canonical_binding.semantic_memberships,
            &source,
            original,
        )?;
        semantic::SemanticPublicationProof::issue(
            &validated,
            &leaf.canonical_binding.semantic_memberships,
            &self.source,
            &self.branches,
            &self.leaf,
        )
    }
    pub(super) fn verify_copy(&self, copied: &Self) -> Result<(), String> {
        if self.source != copied.source
            || self.branches != copied.branches
            || self.leaf != copied.leaf
        {
            return Err(
                "semantic precheck snapshot differs from copied source/branch/leaf bytes".into(),
            );
        }
        Ok(())
    }
    pub(super) fn verify_proof(
        &self,
        proof: &semantic::SemanticPublicationProof,
    ) -> Result<(), String> {
        proof.verify_bytes(&self.source, &self.branches, &self.leaf)
    }
}

pub(super) fn precheck_snapshot(staging: &Path) -> Result<MaterializedSnapshot, String> {
    MaterializedSnapshot::read(&materialized_artifact_dir(staging)?)
}

#[cfg(test)]
pub(super) fn noncanonical_snapshot_for_test(
    source: &[u8],
    branches: &[u8],
    leaf: &[u8],
) -> MaterializedSnapshot {
    MaterializedSnapshot {
        source: source.into(),
        branches: branches.into(),
        leaf: leaf.into(),
    }
}
