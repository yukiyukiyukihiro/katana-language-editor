use std::fs;

use super::super::operational_capture_support::{capture_external_ui, capture_katana_tree};
use super::super::operational_input::{EvidenceRef, FIXED_KATANA_REVISION, KatanaTreeEvidence};
use super::super::operational_output::{capture_bytes, capture_tree};
use super::super::operational_process::{git_files, git_output};
use super::super::operational_repository_provenance::capture_repository_revision;
use super::{ProvenanceCapturePaths, RepositoryProvenanceEvidence, SourceProvenanceEvidence};

pub(super) fn capture_repository_revisions(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<RepositoryProvenanceEvidence, String> {
    let revision_ref = capture_fixed_katana_revision(paths, evidence)?;
    let kle_revision = capture_repository_revision(
        &paths.stage_root,
        &paths.kle_root,
        "kle",
        &paths.run_id,
        evidence,
    )?;
    let kuc_revision = capture_repository_revision(
        &paths.stage_root,
        &paths.kuc_root,
        "kuc",
        &paths.run_id,
        evidence,
    )?;
    Ok(RepositoryProvenanceEvidence {
        revision_ref,
        kle_revision,
        kuc_revision,
    })
}

fn capture_fixed_katana_revision(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<EvidenceRef, String> {
    let revision_bytes = git_output(&paths.katana_root, &["rev-parse", "HEAD"])?;
    if String::from_utf8_lossy(&revision_bytes).trim() != FIXED_KATANA_REVISION {
        return Err("KatanA checkout is not the fixed source-closure revision".into());
    }
    capture_bytes(
        &paths.stage_root,
        "provenance/katana/revision.txt",
        &revision_bytes,
        &paths.run_id,
        "read-only-local-source",
        "git rev-parse HEAD",
        evidence,
    )
}

pub(super) fn capture_source_evidence(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<SourceProvenanceEvidence, String> {
    let katana = capture_katana_evidence(paths, evidence)?;
    let user = capture_user_source_evidence(paths, evidence)?;
    let repositories = capture_repository_trees(paths, evidence)?;
    let generator = capture_generator_schema(paths, evidence)?;
    Ok(SourceProvenanceEvidence {
        katana_tree: katana.tree,
        external_ui: katana.external_ui,
        user_ref: user.user,
        source_universe_ref: user.source_universe,
        alias_ref: user.aliases,
        kle_tree: repositories.kle,
        kuc_tree: repositories.kuc,
        generator_binary: generator.binary,
        generator_schema_ref: generator.schema,
    })
}

struct KatanaProvenanceEvidence {
    tree: Vec<KatanaTreeEvidence>,
    external_ui: Vec<EvidenceRef>,
}

fn capture_katana_evidence(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<KatanaProvenanceEvidence, String> {
    let katana_paths = git_files(&paths.katana_root, &["*.rs"])?;
    let tree = capture_katana_tree(
        &paths.stage_root,
        &paths.katana_root,
        &katana_paths,
        &paths.run_id,
        evidence,
    )?;
    let external_ui = capture_external_ui(
        &paths.stage_root,
        &paths.katana_root,
        &paths.run_id,
        evidence,
    )?;
    Ok(KatanaProvenanceEvidence { tree, external_ui })
}

struct UserSourceProvenanceEvidence {
    user: EvidenceRef,
    source_universe: EvidenceRef,
    aliases: EvidenceRef,
}

fn capture_user_source_evidence(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<UserSourceProvenanceEvidence, String> {
    let user_bytes = fs::read(&paths.user_input)
        .map_err(|error| format!("failed to read user-mandated input: {error}"))?;
    let user = capture_bytes(
        &paths.stage_root,
        "provenance/user-input/user-mandated-leaves.json",
        &user_bytes,
        &paths.run_id,
        "read-only-local-source",
        "docs/v0-1-0-user-mandated-leaves.json",
        evidence,
    )?;
    let source_universe = super::super::operational_provenance_source_universe::capture(
        &paths.stage_root,
        &paths.source_universe,
        &paths.run_id,
        evidence,
    )?;
    let aliases = super::super::operational_provenance_requirements::capture_aliases(
        &paths.stage_root,
        &paths.requirement_source_aliases,
        &paths.run_id,
        evidence,
    )?;
    Ok(UserSourceProvenanceEvidence {
        user,
        source_universe,
        aliases,
    })
}

struct RepositoryTreeEvidence {
    kle: Vec<EvidenceRef>,
    kuc: Vec<EvidenceRef>,
}

fn capture_repository_trees(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<RepositoryTreeEvidence, String> {
    let kle = capture_tree(
        &paths.stage_root,
        &paths.kle_root,
        "kle-tree",
        &paths.run_id,
        evidence,
    )?;
    let kuc = capture_tree(
        &paths.stage_root,
        &paths.kuc_root,
        "kuc-tree",
        &paths.run_id,
        evidence,
    )?;
    Ok(RepositoryTreeEvidence { kle, kuc })
}

struct GeneratorProvenanceEvidence {
    binary: EvidenceRef,
    schema: EvidenceRef,
}

fn capture_generator_schema(
    paths: &ProvenanceCapturePaths,
    evidence: &mut Vec<EvidenceRef>,
) -> Result<GeneratorProvenanceEvidence, String> {
    let (binary, schema) = super::super::operational_provenance_generator::capture(
        &paths.stage_root,
        &paths.generator_schema,
        &paths.run_id,
        evidence,
    )?;
    Ok(GeneratorProvenanceEvidence { binary, schema })
}
