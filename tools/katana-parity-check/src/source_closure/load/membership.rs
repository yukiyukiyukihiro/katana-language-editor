use super::{ArtifactPaths, LoadedArtifacts};
use serde::de::DeserializeOwned;

pub(super) struct MembershipFiles {
    pub(super) source: crate::source_closure::model::SourceClosureArtifact,
    pub(super) source_bytes: Vec<u8>,
    pub(super) branches: crate::source_closure::model::BranchCatalogArtifact,
    pub(super) branch_bytes: Vec<u8>,
    pub(super) leaf: crate::source_closure::model::LeafManifestArtifact,
    pub(super) leaf_bytes: Vec<u8>,
}

impl MembershipFiles {
    pub(super) fn into_loaded(self, paths: &ArtifactPaths) -> Result<LoadedArtifacts, String> {
        Ok(LoadedArtifacts {
            source_closure: self.source,
            source_closure_bytes: self.source_bytes,
            branch_catalog: self.branches,
            branch_catalog_bytes: self.branch_bytes,
            leaf_manifest: self.leaf,
            leaf_manifest_bytes: self.leaf_bytes,
            action_origins: super::read_artifact(&paths.action_origins)
                .map_err(|e| format!("action-origins: {e}"))?,
            execution_record: super::read_artifact(&paths.execution_record)
                .map_err(|e| format!("execution-record: {e}"))?,
            storybook: super::read_artifact(&paths.storybook_artifacts)
                .map_err(|e| format!("storybook-artifacts: {e}"))?,
            context_menu_target_manifest: context_menu(paths)?,
        })
    }
}

fn context_menu(paths: &ArtifactPaths) -> Result<Option<super::ContextMenuTargetManifest>, String> {
    if paths.context_menu_target_manifest.exists() {
        super::read_artifact(&paths.context_menu_target_manifest)
            .map(Some)
            .map_err(|e| format!("context-menu-target-manifest: {e}"))
    } else {
        Ok(None)
    }
}

pub(super) fn read(paths: &ArtifactPaths) -> Result<MembershipFiles, String> {
    let source_bytes = std::fs::read(&paths.source_closure)
        .map_err(|e| format!("source-closure: failed to read publication bytes: {e}"))?;
    let source = serde_json::from_slice(&source_bytes)
        .map_err(|e| format!("source-closure: invalid JSON: {e}"))?;
    let (branches, branch_bytes) =
        read_pair(&paths.branch_catalog).map_err(|e| format!("branch-catalog: {e}"))?;
    let (leaf, leaf_bytes) =
        read_pair(&paths.leaf_manifest).map_err(|e| format!("leaf-manifest: {e}"))?;
    Ok(MembershipFiles {
        source,
        source_bytes,
        branches,
        branch_bytes,
        leaf,
        leaf_bytes,
    })
}

fn read_pair<T: DeserializeOwned>(path: &std::path::Path) -> Result<(T, Vec<u8>), String> {
    let bytes = std::fs::read(path)
        .map_err(|e| format!("missing or unreadable file {}: {e}", path.display()))?;
    let text = std::str::from_utf8(&bytes)
        .map_err(|e| format!("missing or unreadable file {}: {e}", path.display()))?;
    let value = serde_json::from_str(text)
        .map_err(|e| format!("invalid JSON in {}: {e}", path.display()))?;
    Ok((value, bytes))
}

pub(super) fn require_final(
    loaded: &LoadedArtifacts,
    validated: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidatedMembership,
) -> Result<(), String> {
    let reference = validated.source_reference()?;
    reference.require_sdk()?;
    reference
        .bind_final_leaf(
            &loaded.source_closure_bytes,
            &loaded.branch_catalog_bytes,
            &loaded.leaf_manifest_bytes,
        )?
        .require_sdk()
}
