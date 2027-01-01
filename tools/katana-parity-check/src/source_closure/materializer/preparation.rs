use super::PreparedArtifacts;
use super::evidence::EvidenceCapture;
use super::scan;
use crate::source_closure::action_origins::materialize_action_origins;
use crate::source_closure::actual_reference::{ActualReferenceBinding, ActualReferenceVerifier};
use crate::source_closure::branch_catalog::materialize_authenticated_branch_catalog;
use crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence;
use crate::source_closure::context_menu_manifest;
use crate::source_closure::external_ui_dependency::materialize as materialize_external_ui_dependency;
use crate::source_closure::model::{
    ActionOriginsArtifact, BranchCatalogArtifact, ClosureEdge, ManifestRoot, ProfileRecord,
    SourceClosureArtifact, SourceClosureFile, SourceDerivedNativeTargetRecord,
};
use crate::source_closure::native_target;
use crate::source_closure::operational_loader::VerifiedSourceClosureInput;
use crate::source_closure::profile_validation::materialize_profiles;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical as semantic;
use crate::source_closure::scan_state::ScanState;
use leaf::{LeafCaptureContext, build_leaf_manifest};
use std::collections::BTreeMap;
use std::path::Path;

mod leaf;

#[derive(Clone)]
struct TargetManifests {
    native: SourceDerivedNativeTargetRecord,
    context_menu: context_menu_manifest::ContextMenuTargetManifest,
}
struct CatalogFiles {
    branches: BranchCatalogArtifact,
    actions: ActionOriginsArtifact,
    files: Vec<SourceClosureFile>,
}
struct PreparationArtifacts<'a> {
    root: ManifestRoot,
    profiles: Vec<ProfileRecord>,
    targets: TargetManifests,
    capture: EvidenceCapture,
    context: &'a semantic::ValidationContext,
}

pub(super) fn prepare(
    verified: &VerifiedSourceClosureInput,
    katana_root: &Path,
    capture: EvidenceCapture,
    context: &semantic::ValidationContext,
) -> Result<PreparedArtifacts, String> {
    CanonicalLeafBindingEvidence::verify_runtime_requirements()?;
    let binding = ActualReferenceVerifier::bind(verified, katana_root)?;
    let input = binding.input();
    let profiles = materialize_profiles(verified)?;
    let mut state = scan::scan_sources(&binding, input)?;
    let root = input.root.to_manifest_root();
    let targets = materialize_target_manifests(&root, &binding)?;
    assemble_prepared_artifacts(
        PreparationArtifacts {
            root,
            profiles,
            targets,
            capture,
            context,
        },
        &mut state,
        &binding,
    )
}

fn assemble_prepared_artifacts(
    artifacts: PreparationArtifacts<'_>,
    state: &mut ScanState,
    binding: &ActualReferenceBinding<'_>,
) -> Result<PreparedArtifacts, String> {
    let catalog =
        materialize_catalog_and_files(&artifacts.root, &artifacts.profiles, state, binding)?;
    let source = build_source_closure(
        artifacts.root,
        artifacts.profiles,
        catalog.files,
        state,
        binding,
        artifacts.targets.clone(),
    )?;
    let prepared_leaf = build_leaf_manifest(
        source,
        LeafCaptureContext {
            branches: &catalog.branches,
            state,
            capture: artifacts.capture,
            binding,
            context: artifacts.context,
        },
    )?;
    Ok(PreparedArtifacts {
        source: prepared_leaf.source,
        branches: catalog.branches,
        actions: catalog.actions,
        leaf: prepared_leaf.leaf,
        native_target: artifacts.targets.native,
        context_menu: artifacts.targets.context_menu,
    })
}

fn materialize_catalog_and_files(
    root: &ManifestRoot,
    profiles: &[ProfileRecord],
    state: &mut ScanState,
    binding: &ActualReferenceBinding<'_>,
) -> Result<CatalogFiles, String> {
    let branch_catalog =
        materialize_authenticated_branch_catalog(root.clone(), state, profiles, binding)?;
    let edge_index: BTreeMap<_, _> = state
        .edges
        .iter()
        .map(|edge| (edge.id.clone(), edge.clone()))
        .collect();
    let action_origins = materialize_action_origins(root.clone(), state);
    let files = materialize_source_files(state, &edge_index);
    Ok(CatalogFiles {
        branches: branch_catalog,
        actions: action_origins,
        files,
    })
}

fn materialize_target_manifests(
    root: &ManifestRoot,
    binding: &ActualReferenceBinding<'_>,
) -> Result<TargetManifests, String> {
    let source_derived_native_target = native_target::generate(root, binding.katana_root())?;
    let context_menu_target_manifest =
        context_menu_manifest::ContextMenuManifestGenerator::generate(root, binding.katana_root())?;
    Ok(TargetManifests {
        native: source_derived_native_target,
        context_menu: context_menu_target_manifest,
    })
}

fn materialize_source_files(
    state: &mut ScanState,
    edge_index: &BTreeMap<String, ClosureEdge>,
) -> Vec<SourceClosureFile> {
    std::mem::take(&mut state.files)
        .into_iter()
        .map(|(path, file)| SourceClosureFile {
            path,
            sha256: file.sha256,
            incoming_edges: file
                .incoming_edges
                .iter()
                .filter_map(|edge_id| edge_index.get(edge_id).cloned())
                .collect(),
            classification: file.classification,
            classification_rationale: file.classification_rationale,
        })
        .collect()
}

fn build_source_closure(
    root: ManifestRoot,
    profiles: Vec<ProfileRecord>,
    files: Vec<SourceClosureFile>,
    state: &ScanState,
    binding: &ActualReferenceBinding<'_>,
    targets: TargetManifests,
) -> Result<SourceClosureArtifact, String> {
    Ok(SourceClosureArtifact {
        root,
        profiles,
        files,
        external_ui_semantic_dependencies: vec![materialize_external_ui_dependency(binding)?],
        unresolved_edges: state.unresolved_edges.clone(),
        source_derived_native_target: Some(targets.native),
        context_menu_target_manifest: Some(targets.context_menu),
    })
}
