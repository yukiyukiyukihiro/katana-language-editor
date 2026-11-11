use super::super::identity;
use super::evidence::EvidenceCheck;
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    fixed_reference::SdkSourceRoot,
    operational_evidence::{validate_hash, validate_relative_path},
    operational_input::{
        EvidenceRef, FIXED_KATANA_REVISION, INPUT_SCHEMA_VERSION, SourceClosureInput,
    },
};
use std::collections::BTreeMap;

#[path = "root/tree.rs"]
mod tree;
use tree::{validate_closure_files, validate_katana_tree};

pub(super) fn validate_header(
    input: &SourceClosureInput,
    source: &SourceClosureArtifact,
) -> Result<(), String> {
    if input.input_schema_version != INPUT_SCHEMA_VERSION
        || input.root.schema_version != "1"
        || input.root.katana_revision != FIXED_KATANA_REVISION
    {
        return Err("capture witness schema or fixed revision mismatch".into());
    }
    identity::same(
        "witness/source root",
        &input.root.to_manifest_root(),
        &source.root,
    )?;
    if input.katana_seed_paths.is_empty()
        || !input.katana_seed_paths.windows(2).all(|p| p[0] < p[1])
    {
        return Err("capture witness seeds not strictly ordered".into());
    }
    for path in &input.katana_seed_paths {
        validate_relative_path(path)?;
    }
    validate_root_metadata(&input.root)?;
    Ok(())
}

fn validate_root_metadata(
    root: &crate::source_closure::operational_input::RootProvenance,
) -> Result<(), String> {
    crate::source_closure::operational_repository_validation::validate_repository_metadata(root)?;
    validate_root_fingerprints(root)?;
    crate::source_closure::operational_evidence::validate_timestamp(&root.generated_at_utc)?;
    Ok(())
}

fn validate_root_fingerprints(
    root: &crate::source_closure::operational_input::RootProvenance,
) -> Result<(), String> {
    validate_source_fingerprints(root)?;
    validate_build_fingerprints(root)?;
    Ok(())
}

pub(super) fn validate_root<'a>(
    input: &'a SourceClosureInput,
    source: &SourceClosureArtifact,
    sdk: Option<&SdkSourceRoot>,
    check: &mut EvidenceCheck,
) -> Result<BTreeMap<&'a str, &'a str>, String> {
    let root = &input.root;
    validate_root_commands(root)?;
    record_root_evidence(root, check)?;
    let root_files = validate_katana_tree(input, sdk, check)?;
    validate_closure_files(source, &root_files)?;
    validate_remaining_root_evidence(root, check)?;
    Ok(root_files)
}

fn validate_root_commands(
    root: &crate::source_closure::operational_input::RootProvenance,
) -> Result<(), String> {
    let evidence = &root.evidence;
    for revision in [
        &evidence.katana_revision,
        &evidence.kle_revision,
        &evidence.kuc_revision,
    ] {
        if revision.command_or_source != "git rev-parse HEAD" {
            return Err("capture witness revision command mismatch".into());
        }
    }
    for status in [&evidence.kle_worktree_status, &evidence.kuc_worktree_status] {
        if status.command_or_source != "git status --porcelain=v1 --untracked-files=all" {
            return Err("capture witness status command mismatch".into());
        }
    }
    Ok(())
}

fn record_root_evidence(
    root: &crate::source_closure::operational_input::RootProvenance,
    check: &mut EvidenceCheck,
) -> Result<(), String> {
    let evidence = &root.evidence;
    for item in [
        &evidence.katana_revision,
        &evidence.kle_revision,
        &evidence.kle_worktree_status,
        &evidence.kuc_revision,
        &evidence.kuc_worktree_status,
        &evidence.user_mandated_extensions,
        &evidence.source_universe,
        &evidence.requirement_source_aliases,
    ] {
        check.record(item, "read-only-local-source")?;
    }
    if evidence.user_mandated_extensions.sha256 != root.user_mandated_extensions_fingerprint
        || evidence.source_universe.sha256 != root.source_universe_fingerprint
        || evidence.requirement_source_aliases.sha256 != root.requirement_source_aliases_fingerprint
    {
        return Err("capture witness root evidence fingerprint mismatch".into());
    }
    Ok(())
}

fn validate_remaining_root_evidence(
    root: &crate::source_closure::operational_input::RootProvenance,
    check: &mut EvidenceCheck,
) -> Result<(), String> {
    let evidence = &root.evidence;
    check.tree(
        &evidence.katana_external_ui,
        &root.katana_external_ui_fingerprint,
    )?;
    check.tree(&evidence.kle_tree, &root.kle_tree_fingerprint)?;
    check.tree(&evidence.kuc_tree, &root.kuc_tree_fingerprint)?;
    for item in [&evidence.generator_binary, &evidence.generator_schema] {
        check.record(item, "read-only-local-source")?;
    }
    if EvidenceRef::set_fingerprint(&[
        evidence.generator_binary.clone(),
        evidence.generator_schema.clone(),
    ]) != root.generator_fingerprint
    {
        return Err("capture witness generator fingerprint mismatch".into());
    }
    Ok(())
}

fn validate_source_fingerprints(
    root: &crate::source_closure::operational_input::RootProvenance,
) -> Result<(), String> {
    for (hash, label) in [
        (&root.katana_tree_fingerprint, "katana_tree_fingerprint"),
        (
            &root.katana_external_ui_fingerprint,
            "katana_external_ui_fingerprint",
        ),
        (
            &root.user_mandated_extensions_fingerprint,
            "user_mandated_extensions_fingerprint",
        ),
        (
            &root.source_universe_fingerprint,
            "source_universe_fingerprint",
        ),
        (
            &root.requirement_source_aliases_fingerprint,
            "requirement_source_aliases_fingerprint",
        ),
    ] {
        validate_hash(hash, label)?;
    }
    Ok(())
}

fn validate_build_fingerprints(
    root: &crate::source_closure::operational_input::RootProvenance,
) -> Result<(), String> {
    for (hash, label) in [
        (&root.kle_tree_fingerprint, "kle_tree_fingerprint"),
        (&root.kuc_tree_fingerprint, "kuc_tree_fingerprint"),
        (
            &root.release_profile_matrix_fingerprint,
            "release_profile_matrix_fingerprint",
        ),
        (&root.generator_fingerprint, "generator_fingerprint"),
    ] {
        validate_hash(hash, label)?;
    }
    Ok(())
}
