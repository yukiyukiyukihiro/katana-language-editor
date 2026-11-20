use std::path::Path;

use serde::de::DeserializeOwned;

use super::artifact_paths::ArtifactPaths;
use super::context_menu_manifest::ContextMenuTargetManifest;
use super::model::{
    ActionOriginsArtifact, BranchCatalogArtifact, ExecutionRecordArtifact, LeafManifestArtifact,
    SourceClosureArtifact, StorybookArtifacts,
};

mod membership;

pub(super) struct LoadedArtifacts {
    pub(super) source_closure: SourceClosureArtifact,
    pub(super) source_closure_bytes: Vec<u8>,
    pub(super) action_origins: ActionOriginsArtifact,
    pub(super) branch_catalog: BranchCatalogArtifact,
    pub(super) branch_catalog_bytes: Vec<u8>,
    pub(super) leaf_manifest: LeafManifestArtifact,
    pub(super) leaf_manifest_bytes: Vec<u8>,
    pub(super) execution_record: ExecutionRecordArtifact,
    pub(super) storybook: StorybookArtifacts,
    pub(super) context_menu_target_manifest: Option<ContextMenuTargetManifest>,
}

impl LoadedArtifacts {
    pub(super) fn from_paths(artifacts: &ArtifactPaths) -> Result<Self, String> {
        membership::read(artifacts)?.into_loaded(artifacts)
    }

    pub(super) fn require_final_source(
        &self,
        validated: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidatedMembership,
    ) -> Result<(), String> {
        membership::require_final(self, validated)
    }
}

pub(super) fn read_artifact<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|error| format!("missing or unreadable file {}: {error}", path.display()))?;
    serde_json::from_str(&content)
        .map_err(|error| format!("invalid JSON in {}: {error}", path.display()))
}
