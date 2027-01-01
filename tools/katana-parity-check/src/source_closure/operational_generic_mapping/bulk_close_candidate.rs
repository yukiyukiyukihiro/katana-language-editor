use crate::source_closure::{
    artifact_model::LeafStatusRecord,
    fixed_reference::SdkSourceRoot,
    functional_frame_intake::{BulkCloseCase, bulk_close_candidate_input},
    operational_cli::CliOptions,
    requirement_diagnostic::reviewed_bulk_close_candidate,
};
use std::path::Path;

use super::ImmutableMappingInputs;

#[cfg(test)]
mod tests;

#[derive(serde::Serialize)]
struct CandidateBinding<'a> {
    schema: &'static str,
    diagnostic_only: bool,
    case: &'static str,
    leaf_id: String,
    source_candidate_fingerprint: &'a str,
    source_branch_id: &'a str,
    source_branch_excerpt_sha256: &'a str,
    source_closure_sha256: &'a str,
    local_source_binding_sha256: String,
}

pub(in crate::source_closure) fn bind(options: &CliOptions) -> Result<(), String> {
    let case = BulkCloseCase::parse(options.one("case")?)?;
    let directory = Path::new(options.one("artifact-dir")?);
    let inputs = super::load_immutable_inputs(options)?;
    let output = candidate_binding(directory, case, &inputs)?;
    let result = serde_json::to_string(&output).map_err(|error| error.to_string())?;
    println!("{result}");
    Ok(())
}

fn candidate_binding<'a>(
    directory: &Path,
    case: BulkCloseCase,
    inputs: &'a ImmutableMappingInputs,
) -> Result<CandidateBinding<'a>, String> {
    let evidence = &inputs.manifest.canonical_binding;
    let sdk = SdkSourceRoot::open_default()?;
    let candidate = reviewed_bulk_close_candidate(&evidence.structured, &sdk, case.action())?;
    let leafs = evidence.project_leafs(&inputs.branches)?;
    let leaf = projected_leaf(&leafs, &candidate.identity_fingerprint)?;
    Ok(CandidateBinding {
        schema: "kle.bulk-close-candidate-diagnostic.v1",
        diagnostic_only: true,
        case: case.id(),
        leaf_id: leaf.leaf_id.clone(),
        source_candidate_fingerprint: &candidate.identity_fingerprint,
        source_branch_id: &candidate.requirement_binding.branch_id,
        source_branch_excerpt_sha256: &candidate.requirement_binding.source_excerpt_sha256,
        source_closure_sha256: &inputs.source_sha256,
        local_source_binding_sha256: bulk_close_candidate_input(directory, case, candidate)?,
    })
}

fn projected_leaf<'a>(
    leafs: &'a [LeafStatusRecord],
    fingerprint: &str,
) -> Result<&'a LeafStatusRecord, String> {
    let mut matching = leafs
        .iter()
        .filter(|leaf| leaf.source_candidate_fingerprint == fingerprint);
    let leaf = matching
        .next()
        .ok_or("reviewed bulk-close candidate has no projected leaf")?;
    if matching.next().is_some() {
        return Err("reviewed bulk-close candidate has multiple projected leaves".into());
    }
    Ok(leaf)
}
