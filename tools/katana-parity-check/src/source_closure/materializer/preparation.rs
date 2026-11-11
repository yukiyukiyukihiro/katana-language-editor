use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::publication;
use crate::source_closure::action_origins::materialize_action_origins;
use crate::source_closure::actual_reference::ActualReferenceBinding;
use crate::source_closure::branch_catalog::materialize_authenticated_branch_catalog;
use crate::source_closure::context_menu_manifest;
use crate::source_closure::external_ui_dependency::materialize as materialize_external_ui_dependency;
use crate::source_closure::model::{
    ActionOriginsArtifact, BranchCatalogArtifact, LeafManifestArtifact, ProfileRecord,
    SourceClosureArtifact, SourceClosureFile,
};
use crate::source_closure::native_target;
use crate::source_closure::scan_state::ScanState;

pub(super) struct PreparedCatalogs {
    pub(super) source: SourceClosureArtifact,
    pub(super) branches: BranchCatalogArtifact,
    actions: ActionOriginsArtifact,
}

impl PreparedCatalogs {
    pub(super) fn publish(
        self,
        artifact_dir: &Path,
        source_bytes: &[u8],
        leaf: &LeafManifestArtifact,
    ) -> Result<PathBuf, String> {
        let native_target = self
            .source
            .source_derived_native_target
            .as_ref()
            .ok_or("prepared source is missing native targets")?;
        let context_menu = self
            .source
            .context_menu_target_manifest
            .as_ref()
            .ok_or("prepared source is missing the context-menu target")?;
        publication::write_artifacts(
            artifact_dir,
            source_bytes,
            &self.branches,
            &self.actions,
            leaf,
            native_target,
            context_menu,
        )
    }
}

pub(super) fn prepare_catalogs(
    profiles: Vec<ProfileRecord>,
    binding: &ActualReferenceBinding<'_>,
    state: &mut ScanState,
) -> Result<PreparedCatalogs, String> {
    let root = binding.input().root.to_manifest_root();
    let source_derived_native_target = native_target::generate(&root, binding.katana_root())?;
    let context_menu_target_manifest =
        context_menu_manifest::ContextMenuManifestGenerator::generate(
            &root,
            binding.katana_root(),
        )?;
    let branches =
        materialize_authenticated_branch_catalog(root.clone(), state, &profiles, binding)?;
    let actions = materialize_action_origins(root.clone(), state);
    let source = SourceClosureArtifact {
        root,
        profiles,
        files: take_source_files(state),
        external_ui_semantic_dependencies: vec![materialize_external_ui_dependency(binding)],
        unresolved_edges: state.unresolved_edges.clone(),
        source_derived_native_target: Some(source_derived_native_target),
        context_menu_target_manifest: Some(context_menu_target_manifest),
    };
    Ok(PreparedCatalogs {
        source,
        branches,
        actions,
    })
}

fn take_source_files(state: &mut ScanState) -> Vec<SourceClosureFile> {
    let edge_index: BTreeMap<_, _> = state
        .edges
        .iter()
        .map(|edge| (edge.id.as_str(), edge))
        .collect();
    std::mem::take(&mut state.files)
        .into_iter()
        .map(|(path, file)| SourceClosureFile {
            path,
            sha256: file.sha256,
            incoming_edges: file
                .incoming_edges
                .iter()
                .filter_map(|edge_id| edge_index.get(edge_id.as_str()).copied().cloned())
                .collect(),
            classification: file.classification,
            classification_rationale: file.classification_rationale,
        })
        .collect()
}
