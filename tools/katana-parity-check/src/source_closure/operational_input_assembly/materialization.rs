use std::io::Write;
use std::path::{Path, PathBuf};

use crate::source_closure::materializer::SourceClosureMaterializer;
use crate::source_closure::operational_cli::CliOptions;
use crate::source_closure::operational_loader::{
    SourceClosureInputLoaderVerifier, VerifiedSourceClosureInput,
};
use crate::source_closure::operational_paths::canonical_dir;
use crate::source_closure::{operational_publication, operational_staging};

pub(in crate::source_closure) fn materialize_closure(options: &CliOptions) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let canonical_root = Path::new(options.one("canonical-root")?);
    let (staging, verified) = verified_materialization_input(input_path)?;
    let materialized = staging.join("materialized");
    let output = SourceClosureMaterializer::materialize(&verified, &katana_root, &materialized)?;
    operational_publication::publish(&staging, input_path, &verified, canonical_root)?;
    println!("materialized source closure {}", output.display());
    Ok(())
}

pub(in crate::source_closure) fn stage_source_closure(options: &CliOptions) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let (staging, verified) = verified_materialization_input(input_path)?;
    let output = SourceClosureMaterializer::stage_for_collection(
        &verified,
        &katana_root,
        &staging.join("source-collection"),
    )?;
    println!("staged source closure for collection {}", output.display());
    Ok(())
}

pub(in crate::source_closure) fn inspect_canonical_memberships(
    options: &CliOptions,
) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let (_, verified) = verified_materialization_input(input_path)?;
    let evidence = SourceClosureMaterializer::inspect_memberships(&verified, &katana_root)?;
    write_inspection("membership", &evidence)
}

pub(in crate::source_closure) fn inspect_reviewed_search_mapping(
    options: &CliOptions,
) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let (_, verified) = verified_materialization_input(input_path)?;
    let evidence = SourceClosureMaterializer::inspect_search_mapping(&verified, &katana_root)?;
    write_inspection("search mapping", &evidence)
}

pub(in crate::source_closure) fn inspect_source_candidates(
    options: &CliOptions,
) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let (_, verified) = verified_materialization_input(input_path)?;
    let evidence = SourceClosureMaterializer::inspect_source_candidates(&verified, &katana_root)?;
    write_inspection("source candidate", &evidence)
}

pub(in crate::source_closure) fn inspect_reviewed_text_edit_mapping(
    options: &CliOptions,
) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let (_, verified) = verified_materialization_input(input_path)?;
    let evidence = SourceClosureMaterializer::inspect_text_edit_mapping(&verified, &katana_root)?;
    write_inspection("text edit mapping", &evidence)
}

pub(in crate::source_closure) fn inspect_reviewed_tab_popup_mapping(
    options: &CliOptions,
) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let (_, verified) = verified_materialization_input(input_path)?;
    let evidence = SourceClosureMaterializer::inspect_tab_popup_mapping(&verified, &katana_root)?;
    write_inspection("tab popup mapping", &evidence)
}

pub(in crate::source_closure) fn inspect_reviewed_mapping_catalog(
    options: &CliOptions,
) -> Result<(), String> {
    let input_path = Path::new(options.one("input")?);
    let katana_root = canonical_dir(options.one("katana-repo")?, "KatanA")?;
    let (_, verified) = verified_materialization_input(input_path)?;
    let evidence = SourceClosureMaterializer::inspect_reviewed_catalog(&verified, &katana_root)?;
    write_inspection("reviewed source mapping catalog", &evidence)
}

fn write_inspection(kind: &str, evidence: &impl serde::Serialize) -> Result<(), String> {
    let mut output = std::io::stdout().lock();
    serde_json::to_writer(&mut output, evidence)
        .map_err(|error| format!("failed to write {kind} inspection JSON: {error}"))?;
    output
        .write_all(b"\n")
        .map_err(|error| format!("failed to finish {kind} inspection JSON: {error}"))
}

fn verified_materialization_input(
    input_path: &Path,
) -> Result<(PathBuf, VerifiedSourceClosureInput), String> {
    let staging = operational_staging::staging_root_for_input(input_path)?;
    operational_staging::validate_profile_staging(&staging)?;
    operational_staging::validate_validation_receipt(&staging, input_path)?;
    let verified = SourceClosureInputLoaderVerifier::load(input_path)?;
    Ok((staging, verified))
}
