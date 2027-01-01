use std::{fs, path::Path};

use super::super::operational_input::{
    EvidenceRef, FIXED_KATANA_REVISION, KatanaTreeEvidence, RootEvidence, RootProvenance,
    SourceClosureInput,
};
use super::super::operational_output::write_canonical_json;
use super::super::operational_time::utc_timestamp;
use super::{
    MatrixProvenanceEvidence, ProvenanceCapturePaths, RepositoryProvenanceEvidence,
    SourceProvenanceEvidence,
};

pub(super) fn build_root_provenance(
    revisions: RepositoryProvenanceEvidence,
    source: SourceProvenanceEvidence,
    matrix: MatrixProvenanceEvidence,
) -> Result<RootProvenance, String> {
    let mut root = RootProvenance {
        schema_version: "1".into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        kle_revision: revisions.kle_revision.revision.clone(),
        kle_worktree_clean: true,
        kuc_revision: revisions.kuc_revision.revision.clone(),
        kuc_worktree_clean: true,
        katana_tree_fingerprint: KatanaTreeEvidence::set_fingerprint(&source.katana_tree),
        katana_external_ui_fingerprint: EvidenceRef::set_fingerprint(&source.external_ui),
        user_mandated_extensions_fingerprint: source.user_ref.sha256.clone(),
        source_universe_fingerprint: source.source_universe_ref.sha256.clone(),
        requirement_source_aliases_fingerprint: source.alias_ref.sha256.clone(),
        kle_tree_fingerprint: EvidenceRef::set_fingerprint(&source.kle_tree),
        kuc_tree_fingerprint: EvidenceRef::set_fingerprint(&source.kuc_tree),
        release_profile_matrix_fingerprint: String::new(),
        generator_fingerprint: EvidenceRef::set_fingerprint(&[
            source.generator_binary.clone(),
            source.generator_schema_ref.clone(),
        ]),
        generated_at_utc: utc_timestamp()?,
        evidence: build_root_evidence(revisions, source, matrix.evidence),
    };
    set_matrix_fingerprint(&mut root, matrix.probes);
    Ok(root)
}

fn build_root_evidence(
    revisions: RepositoryProvenanceEvidence,
    source: SourceProvenanceEvidence,
    matrix_evidence: Vec<EvidenceRef>,
) -> RootEvidence {
    RootEvidence {
        katana_revision: revisions.revision_ref,
        kle_revision: revisions.kle_revision.revision_evidence,
        kle_worktree_status: revisions.kle_revision.worktree_status_evidence,
        kuc_revision: revisions.kuc_revision.revision_evidence,
        kuc_worktree_status: revisions.kuc_revision.worktree_status_evidence,
        katana_tree: source.katana_tree,
        katana_external_ui: source.external_ui,
        user_mandated_extensions: source.user_ref,
        source_universe: source.source_universe_ref,
        requirement_source_aliases: source.alias_ref,
        kle_tree: source.kle_tree,
        kuc_tree: source.kuc_tree,
        release_profile_matrix: matrix_evidence,
        generator_binary: source.generator_binary,
        generator_schema: source.generator_schema_ref,
    }
}

fn set_matrix_fingerprint(
    root: &mut RootProvenance,
    probes: Vec<super::super::operational_input::ProfileProbeInput>,
) {
    let input_for_matrix = SourceClosureInput {
        input_schema_version: "1".into(),
        katana_seed_paths: vec!["capture-seeds-required-at-assemble".into()],
        root: root.clone(),
        profile_probes: probes,
    };
    root.release_profile_matrix_fingerprint = input_for_matrix.matrix_fingerprint();
}

pub(super) fn write_provenance(
    paths: &ProvenanceCapturePaths,
    root: &RootProvenance,
) -> Result<(), String> {
    write_canonical_json(&paths.stage_provenance_dir.join("root.json"), root)?;
    fs::create_dir_all(paths.provenance_dir.parent().unwrap_or(Path::new(".")))
        .map_err(|error| format!("failed to create provenance output directory: {error}"))?;
    fs::rename(&paths.stage_provenance_dir, &paths.provenance_dir)
        .map_err(|error| format!("failed to finalize immutable provenance output: {error}"))?;
    Ok(())
}
