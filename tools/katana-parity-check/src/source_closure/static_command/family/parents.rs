use super::super::{population, registration, requirement, source};
use super::{
    identity::{digest, require_same},
    inputs::FamilySourceBundle,
    model::FamilyParents,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::ValidatedScopeSourceBytes,
    fingerprint::sha256_hex,
    requirement_binding::RequirementBindingResult,
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

#[derive(Clone, Copy)]
pub(in crate::source_closure) struct FamilyContext<'a> {
    pub(in crate::source_closure) source: &'a SourceClosureArtifact,
    pub(in crate::source_closure) source_bytes: &'a [u8],
    pub(in crate::source_closure) branches: &'a BranchCatalogArtifact,
    pub(in crate::source_closure) branch_bytes: &'a [u8],
    pub(in crate::source_closure) t2: &'a RequirementBindingResult,
    pub(in crate::source_closure) t3: &'a SourceActionBindingReport,
    pub(in crate::source_closure) structured: &'a StructuredLeafCandidatesReport,
    pub(in crate::source_closure) requirements: &'a [u8],
    pub(in crate::source_closure) sources: &'a [ValidatedScopeSourceBytes<'a>],
}

pub(super) fn derive(
    context: &FamilyContext<'_>,
    bytes: &source::VerifiedSourceBytes,
    bundle: &FamilySourceBundle,
) -> Result<FamilyParents, String> {
    verify_final_bytes(context)?;
    verify_structured(context)?;
    let legacy = source::parents(bytes, context.t2, context.t3, context.structured)?;
    let requirement = requirement::derive(context.requirements, context.t2)?;
    let inventory = registration::derive(bytes)?;
    let (legacy_raw_routes, raw_file_routes_sha256) =
        population::raw_routes(bytes, registration::file_commands(&inventory)?, context.t3)
            .map_err(|error| error.to_string())?;
    Ok(FamilyParents {
        legacy,
        requirement,
        final_source_sha256: sha256_hex(context.source_bytes),
        final_branch_sha256: sha256_hex(context.branch_bytes),
        manifest_sha256: bundle.manifest_digest()?,
        raw_t2_sha256: digest(context.t2)?,
        raw_t3_sha256: digest(context.t3)?,
        structured_sha256: digest(context.structured)?,
        raw_file_routes_sha256,
        legacy_raw_routes,
    })
}

fn verify_structured(context: &FamilyContext<'_>) -> Result<(), String> {
    let expected = StructuredLeafCandidatesReport::build(
        context.source,
        context.branches,
        context.t2,
        context.t3,
    )?;
    require_same(context.structured, &expected)
}

fn verify_final_bytes(context: &FamilyContext<'_>) -> Result<(), String> {
    let source: SourceClosureArtifact =
        serde_json::from_slice(context.source_bytes).map_err(|error| error.to_string())?;
    let branches: BranchCatalogArtifact =
        serde_json::from_slice(context.branch_bytes).map_err(|error| error.to_string())?;
    require_same(context.source, &source)?;
    require_same(context.branches, &branches)
}
