use std::path::Path;

use serde_json::to_writer_pretty;

use super::super::artifact_paths::ArtifactPaths;
use super::super::canonical_leaf_binding::CanonicalLeafBindingEvidence;
use super::super::model::*;

#[path = "validator_test_support/canonical_source.rs"]
mod canonical_source;
#[path = "validator_test_support/samples.rs"]
mod samples;

#[path = "validator_test_support/facts.rs"]
mod facts;

use facts::{action_artifact, branch_artifact, execution_artifact};
use samples::{sample_profile, sample_root};

pub(super) fn write_file<T: serde::Serialize>(path: &Path, artifact: &T) -> Result<(), String> {
    let parent = path
        .parent()
        .ok_or_else(|| "artifact path has no parent".to_string())?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("failed to create temp dir {}: {error}", parent.display()))?;
    let file = std::fs::File::create(path)
        .map_err(|error| format!("failed to create temp artifact {}: {error}", path.display()))?;
    to_writer_pretty(file, artifact)
        .map_err(|error| format!("failed to serialize {}: {error}", path.display()))
}

pub(super) fn complete_artifacts(dir: &Path) -> Result<ArtifactPaths, String> {
    let leaf_id = "menu.editor.format_bold".to_string();
    let root = fixture_root();
    let (source_root, source_anchors) = source_artifact(root.clone())?;
    let action_root = action_artifact(root.clone(), &leaf_id);
    let branch_root = branch_artifact(root.clone(), &leaf_id);
    let canonical_binding = super::super::canonical_leaf_binding::CanonicalLeafBindingEvidence::build_with_source_anchors(
        &source_root, &branch_root, &super::super::scan_state::ScanState::default(), source_anchors,
    )?;
    let leaf_root = leaf_artifact(root.clone(), leaf_id.clone(), canonical_binding);
    let execution_root = execution_artifact(root.clone(), &leaf_id);
    write_complete_artifacts(
        dir,
        &leaf_id,
        source_root,
        action_root,
        branch_root,
        leaf_root,
        execution_root,
    )
}

fn fixture_root() -> ManifestRoot {
    let mut root = sample_root();
    root.katana_revision = super::super::operational_input::FIXED_KATANA_REVISION.into();
    root.requirement_source_aliases_fingerprint = super::super::fingerprint::sha256_hex(
        super::super::source_requirement_alias_ledger::ALIAS_LEDGER.as_bytes(),
    );
    root
}

fn source_artifact(
    root: ManifestRoot,
) -> Result<
    (
        SourceClosureArtifact,
        super::super::source_anchor_binding::SourceAnchorEvidence,
    ),
    String,
> {
    let mut source = SourceClosureArtifact {
        root,
        profiles: CANONICAL_PROFILE_IDS
            .iter()
            .map(|id| sample_profile(id))
            .collect(),
        files: vec![SourceClosureFile {
            path: "crates/katana-ui/src/views/panels/editor/text_edit.rs".to_string(),
            sha256: "sha256:text".to_string(),
            incoming_edges: vec![],
            classification: "editor_direct_ui".to_string(),
            classification_rationale: "direct editor source".to_string(),
        }],
        external_ui_semantic_dependencies: vec![],
        unresolved_edges: vec![],
        source_derived_native_target: None,
        context_menu_target_manifest: None,
    };
    let katana_root = super::super::fixed_reference::fixed_reference_root()?;
    let (_, anchors) = canonical_source::capture(&mut source, katana_root)?;
    Ok((source, anchors))
}

fn leaf_artifact(
    root: ManifestRoot,
    leaf_id: String,
    canonical_binding: CanonicalLeafBindingEvidence,
) -> LeafManifestArtifact {
    LeafManifestArtifact {
        root,
        canonical_binding,
        leafs: vec![leaf_record(leaf_id)],
    }
}

fn leaf_record(leaf_id: String) -> LeafStatusRecord {
    LeafStatusRecord {
        leaf_id,
        source_candidate_fingerprint: "legacy-fixture-not-canonical".to_string(),
        requirement_origin: RequirementOrigin {
            kind: "katana_source".to_string(),
            span: "src/lib.rs:11".to_string(),
        },
        source_branches: vec!["branch-format-bold".to_string()],
        action_origin_ids: vec!["AppAction::FormatBold".to_string()],
        required_profile_ids: CANONICAL_PROFILE_IDS
            .iter()
            .map(|id| (*id).to_string())
            .collect(),
        visible_path: vec![
            "menu".to_string(),
            "editor".to_string(),
            "format_bold".to_string(),
        ],
        state_preconditions: vec!["is_text".to_string()],
        kuc_component: "Egui".to_string(),
        kle_public_show_signature: "public_show_leaf".to_string(),
        kle_opaque_transit: "transit".to_string(),
        declared_effect_kind: "in_process_host_effect".to_string(),
        host_e2e: passing_host_requirement(),
        execution_id: Some("exec-format-bold".to_string()),
        storybook_stage_id: "story-format-bold".to_string(),
        status: "passing".to_string(),
    }
}

fn passing_host_requirement() -> KatanaHostE2eRequirement {
    KatanaHostE2eRequirement {
        state: KatanaHostE2eState::Passing,
        adoption_issue_url: KATANA_ADOPTION_ISSUE_URL.to_string(),
    }
}

fn write_complete_artifacts(
    dir: &Path,
    leaf_id: &str,
    source: SourceClosureArtifact,
    action: ActionOriginsArtifact,
    branches: BranchCatalogArtifact,
    leaf: LeafManifestArtifact,
    execution: ExecutionRecordArtifact,
) -> Result<ArtifactPaths, String> {
    let story = super::validator_test_storybook::complete_storybook_artifacts(
        dir,
        source.root.clone(),
        leaf_id,
    )?;
    let paths = ArtifactPaths::from_dir(dir);
    std::fs::write(&paths.source_closure, source.publication_bytes()?)
        .map_err(|error| format!("failed to write source closure fixture: {error}"))?;
    write_file(&paths.action_origins, &action)?;
    write_file(&paths.branch_catalog, &branches)?;
    write_file(&paths.leaf_manifest, &leaf)?;
    write_file(&paths.execution_record, &execution)?;
    write_file(&paths.storybook_artifacts, &story)?;
    Ok(paths)
}

pub(super) fn profile_partition_fixture(
    root: ManifestRoot,
) -> (LeafStatusRecord, ActionOriginsArtifact) {
    let leaf = leaf_record("menu.editor.format_bold".into());
    let actions = facts::action_artifact(root, &leaf.leaf_id);
    (leaf, actions)
}
