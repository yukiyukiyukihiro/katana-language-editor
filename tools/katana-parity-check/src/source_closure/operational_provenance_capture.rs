use std::{fs, path::Path};

use super::operational_cli::{CliOptions, PROVENANCE_PREFIX};
use super::operational_input::{EvidenceRef, KatanaTreeEvidence};
use super::operational_paths::{canonical_dir, canonical_file, capture_run_id, staging_root};

mod evidence;
mod matrix;
mod root;

pub(super) fn capture_provenance(options: &CliOptions) -> Result<(), String> {
    let paths = prepare_provenance_capture(options)?;
    let mut local_evidence = Vec::new();
    let revisions = evidence::capture_repository_revisions(&paths, &mut local_evidence)?;
    let source = evidence::capture_source_evidence(&paths, &mut local_evidence)?;
    let matrix = matrix::capture_matrix_evidence(&paths, &mut local_evidence)?;
    let root = root::build_root_provenance(revisions, source, matrix)?;
    root::write_provenance(&paths, &root)
}

struct ProvenanceCapturePaths {
    output_root: std::path::PathBuf,
    katana_root: std::path::PathBuf,
    kle_root: std::path::PathBuf,
    kuc_root: std::path::PathBuf,
    user_input: std::path::PathBuf,
    source_universe: std::path::PathBuf,
    requirement_source_aliases: std::path::PathBuf,
    generator_schema: std::path::PathBuf,
    run_id: String,
    provenance_dir: std::path::PathBuf,
    stage_root: std::path::PathBuf,
    stage_provenance_dir: std::path::PathBuf,
}

struct RepositoryProvenanceEvidence {
    revision_ref: EvidenceRef,
    kle_revision: super::operational_repository_provenance::RepositoryRevisionCapture,
    kuc_revision: super::operational_repository_provenance::RepositoryRevisionCapture,
}

struct SourceProvenanceEvidence {
    katana_tree: Vec<KatanaTreeEvidence>,
    external_ui: Vec<EvidenceRef>,
    user_ref: EvidenceRef,
    source_universe_ref: EvidenceRef,
    alias_ref: EvidenceRef,
    kle_tree: Vec<EvidenceRef>,
    kuc_tree: Vec<EvidenceRef>,
    generator_binary: EvidenceRef,
    generator_schema_ref: EvidenceRef,
}

struct MatrixProvenanceEvidence {
    probes: Vec<super::operational_input::ProfileProbeInput>,
    evidence: Vec<EvidenceRef>,
}

struct ProvenanceInputPaths {
    katana_root: std::path::PathBuf,
    kle_root: std::path::PathBuf,
    kuc_root: std::path::PathBuf,
    user_input: std::path::PathBuf,
    source_universe: std::path::PathBuf,
    requirement_source_aliases: std::path::PathBuf,
    generator_schema: std::path::PathBuf,
}

struct ProvenanceStaging {
    provenance_dir: std::path::PathBuf,
    stage_root: std::path::PathBuf,
    stage_provenance_dir: std::path::PathBuf,
}

fn prepare_provenance_capture(options: &CliOptions) -> Result<ProvenanceCapturePaths, String> {
    let output_root = staging_root(options.one("output-dir")?, options)?;
    let input_paths = canonicalize_provenance_inputs(options)?;
    let run_id = capture_run_id(options)?;
    let staging = create_provenance_staging(&output_root, &run_id)?;
    Ok(ProvenanceCapturePaths {
        output_root,
        katana_root: input_paths.katana_root,
        kle_root: input_paths.kle_root,
        kuc_root: input_paths.kuc_root,
        user_input: input_paths.user_input,
        source_universe: input_paths.source_universe,
        requirement_source_aliases: input_paths.requirement_source_aliases,
        generator_schema: input_paths.generator_schema,
        run_id,
        provenance_dir: staging.provenance_dir,
        stage_root: staging.stage_root,
        stage_provenance_dir: staging.stage_provenance_dir,
    })
}

fn create_provenance_staging(
    output_root: &Path,
    run_id: &str,
) -> Result<ProvenanceStaging, String> {
    let provenance_dir = output_root.join(PROVENANCE_PREFIX);
    if provenance_dir.exists() {
        return Err(format!(
            "provenance output already exists and is immutable: {}",
            provenance_dir.display()
        ));
    }
    let stage_root = output_root
        .join(".staging")
        .join(format!("provenance-{run_id}"));
    let stage_provenance_dir = stage_root.join(PROVENANCE_PREFIX);
    fs::create_dir_all(&stage_provenance_dir)
        .map_err(|error| format!("failed to create provenance staging directory: {error}"))?;
    Ok(ProvenanceStaging {
        provenance_dir,
        stage_root,
        stage_provenance_dir,
    })
}

fn canonicalize_provenance_inputs(options: &CliOptions) -> Result<ProvenanceInputPaths, String> {
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let kle_root = canonical_dir(options.one("kle-repo")?, "KLE")?;
    let kuc_root = canonical_dir(options.one("kuc-repo")?, "KUC")?;
    let user_input = canonical_file(options.one("user-input")?, "user-mandated input")?;
    let source_universe = canonical_file(options.one("source-universe")?, "source-universe input")?;
    let requirement_source_aliases = canonical_file(
        options.one("requirement-source-aliases")?,
        "requirement source aliases",
    )?;
    let generator_schema = canonical_file(options.one("generator-schema")?, "generator schema")?;
    Ok(ProvenanceInputPaths {
        katana_root,
        kle_root,
        kuc_root,
        user_input,
        source_universe,
        requirement_source_aliases,
        generator_schema,
    })
}
