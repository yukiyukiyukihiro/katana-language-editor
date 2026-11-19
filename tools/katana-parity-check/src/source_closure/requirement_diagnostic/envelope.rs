use std::path::Path;

use super::super::{
    action_origins::materialize_action_origins,
    branch_catalog::materialize_captured_branch_catalog,
    generic_interaction_mapping::reviewed_catalog::source_selection::{self, SourceSelection},
    model::{ActionOriginsArtifact, BranchCatalogArtifact, SourceClosureArtifact},
    operational_input::FIXED_KATANA_REVISION,
    requirement_binding::RequirementBindingResult,
    requirement_source_inventory::RequirementSourceInventoryReport,
    source_action_binding::SourceActionBindingReport,
    source_requirement_alias_ledger::RequirementSourceAliasLedger,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};
use super::{DIAGNOSTIC_SCHEMA, analysis::DiagnosticCapture};

mod routes;
use routes::RouteDiagnostics;

#[derive(serde::Serialize)]
pub(super) struct DiagnosticEnvelope {
    pub(super) schema_version: &'static str,
    pub(super) diagnostic_only: bool,
    pub(super) execution_performed: bool,
    pub(super) passing_claimed: bool,
    pub(super) fixed_katana_revision: &'static str,
    pub(super) source_closure: SourceClosureArtifact,
    pub(super) branch_catalog: BranchCatalogArtifact,
    pub(super) action_origins: ActionOriginsArtifact,
    pub(super) requirement_bindings: RequirementBindingResult,
    pub(super) requirement_source_inventory: RequirementSourceInventoryReport,
    pub(super) all_requirement_bindings: RequirementBindingResult,
    pub(super) source_action_bindings: SourceActionBindingReport,
    pub(super) source_leaf_candidates: StructuredLeafCandidatesReport,
    source_selection_diagnostic: SourceSelection,
    #[serde(flatten)]
    routes: RouteDiagnostics,
}

struct RequirementAnalysis {
    bindings: RequirementBindingResult,
    inventory: RequirementSourceInventoryReport,
    all_bindings: RequirementBindingResult,
    source_action_bindings: SourceActionBindingReport,
    source_leaf_candidates: StructuredLeafCandidatesReport,
}

impl RequirementAnalysis {
    fn collect(
        captured: &DiagnosticCapture,
        branches: &BranchCatalogArtifact,
    ) -> Result<Self, String> {
        let source = &captured.source;
        let state = &captured.state;
        let requirements = &captured.requirements;
        let bindings = RequirementSourceAliasLedger::bind_verified_requirements(source, branches)?;
        let inventory = RequirementSourceInventoryReport::build(
            requirements,
            source,
            &RequirementSourceAliasLedger::verified_alias_entries()?,
        )?;
        let all_bindings = RequirementBindingResult::build(&inventory.entries(), source, branches)?;
        let source_action_bindings =
            SourceActionBindingReport::build(state, source, &all_bindings)?;
        let source_leaf_candidates = StructuredLeafCandidatesReport::build(
            source,
            branches,
            &all_bindings,
            &source_action_bindings,
        )?;
        Ok(Self {
            bindings,
            inventory,
            all_bindings,
            source_action_bindings,
            source_leaf_candidates,
        })
    }
}

impl DiagnosticEnvelope {
    pub(super) fn collect(katana_root: &Path, captured: DiagnosticCapture) -> Result<Self, String> {
        let (branches, actions) = source_artifacts(&captured)?;
        let requirements = RequirementAnalysis::collect(&captured, &branches)?;
        let source_selection_diagnostic =
            select_sources(&captured, &branches, &actions, &requirements)?;
        let routes = RouteDiagnostics::collect(katana_root, &branches, &requirements)?;
        captured.verify_unchanged(katana_root)?;
        Ok(Self {
            schema_version: DIAGNOSTIC_SCHEMA,
            diagnostic_only: true,
            execution_performed: false,
            passing_claimed: false,
            fixed_katana_revision: FIXED_KATANA_REVISION,
            source_closure: captured.source,
            branch_catalog: branches,
            action_origins: actions,
            requirement_bindings: requirements.bindings,
            requirement_source_inventory: requirements.inventory,
            all_requirement_bindings: requirements.all_bindings,
            source_action_bindings: requirements.source_action_bindings,
            source_leaf_candidates: requirements.source_leaf_candidates,
            source_selection_diagnostic,
            routes,
        })
    }
}

fn select_sources(
    captured: &DiagnosticCapture,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    requirements: &RequirementAnalysis,
) -> Result<SourceSelection, String> {
    source_selection::inspect(
        &requirements.source_leaf_candidates,
        &captured.source,
        branches,
        &requirements.all_bindings,
        &requirements.source_action_bindings,
        actions,
        &captured.authenticated_sources()?,
    )
}

fn source_artifacts(
    captured: &DiagnosticCapture,
) -> Result<(BranchCatalogArtifact, ActionOriginsArtifact), String> {
    let root = &captured.source.root;
    let branches = materialize_captured_branch_catalog(
        root.clone(),
        &captured.state,
        &captured.authenticated_sources()?,
    )?;
    let actions = materialize_action_origins(root.clone(), &captured.state);
    Ok((branches, actions))
}

#[cfg(test)]
#[path = "source_selection_tests.rs"]
mod source_selection_tests;
