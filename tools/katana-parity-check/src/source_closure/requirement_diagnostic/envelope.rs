use std::path::Path;

use super::super::{
    action_origins::materialize_action_origins,
    branch_catalog::materialize_branch_catalog,
    model::{ActionOriginsArtifact, BranchCatalogArtifact, SourceClosureArtifact},
    operational_input::FIXED_KATANA_REVISION,
    requirement_binding::RequirementBindingResult,
    requirement_source_inventory::RequirementSourceInventoryReport,
    source_action_binding::SourceActionBindingReport,
    source_requirement_alias_ledger::RequirementSourceAliasLedger,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};
use super::breadcrumb_route::{self, BreadcrumbDiagnostic};
use super::collapse_relation::{self, CollapseRelationDiagnostic};
use super::document_update::{self, DocumentUpdateDiagnostic};
use super::file_command_route::{self, FileCommandRouteDiagnostic};
use super::workspace_search_route::{self, WorkspaceSearchRouteDiagnostic};
use super::{DIAGNOSTIC_SCHEMA, analysis::DiagnosticCapture};
use super::{
    exact_no_action_branch::{ExactNoActionBranchEvidence, capture_exact_no_action_branch},
    image_ingest_route::{self, ImageIngestRouteDiagnostic},
    layout_route::{self, LayoutRouteDiagnostic},
    no_branch_reference::{NoBranchReferenceEvidence, build_no_branch_reference_evidence},
    preview_side_rail::{self, PreviewSideRailRoutes},
    problems_panel::{self, ProblemsPanelDiagnostic},
    scroll_lifecycle::{self, ScrollLifecycleDiagnostic},
    source_address_route::{self, SourceAddressDiagnostic},
    tab_drag_route::{self, TabDragRouteDiagnostic},
    tab_group_popup_route::{self, TabGroupPopupDiagnostic},
    task_toggle_route::{self, TaskToggleRouteDiagnostic},
    theme_refresh::{self, ThemeRefreshDiagnostic},
    toggle_collapse::{self, ToggleCollapseDiagnostic},
};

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

#[derive(serde::Serialize)]
struct RouteDiagnostics {
    no_branch_reference_evidence: NoBranchReferenceEvidence,
    exact_no_action_branch: ExactNoActionBranchEvidence,
    toggle_collapse_diagnostic: ToggleCollapseDiagnostic,
    collapse_relation_diagnostic: CollapseRelationDiagnostic,
    breadcrumb_route_diagnostic: BreadcrumbDiagnostic,
    document_update_diagnostic: DocumentUpdateDiagnostic,
    scroll_lifecycle_diagnostic: ScrollLifecycleDiagnostic,
    source_address_diagnostic: SourceAddressDiagnostic,
    tab_drag_route_diagnostic: TabDragRouteDiagnostic,
    tab_group_popup_diagnostic: TabGroupPopupDiagnostic,
    task_toggle_route_diagnostic: TaskToggleRouteDiagnostic,
    layout_route_diagnostic: LayoutRouteDiagnostic,
    file_command_route_diagnostic: FileCommandRouteDiagnostic,
    image_ingest_route_diagnostic: ImageIngestRouteDiagnostic,
    preview_side_rail_diagnostic: PreviewSideRailRoutes,
    theme_refresh_diagnostic: ThemeRefreshDiagnostic,
    problems_panel_diagnostic: ProblemsPanelDiagnostic,
    workspace_search_route_diagnostic: WorkspaceSearchRouteDiagnostic,
}

impl RouteDiagnostics {
    fn collect(
        katana_root: &Path,
        branches: &BranchCatalogArtifact,
        requirements: &RequirementAnalysis,
    ) -> Result<Self, String> {
        let no_branch_reference_evidence =
            build_no_branch_reference_evidence(katana_root, &requirements.all_bindings.unresolved)?;
        let exact_no_action_branch = capture_exact_no_action_branch(katana_root, branches)?;
        let toggle_collapse_diagnostic = toggle_collapse::audit(katana_root)?;
        let candidates = &requirements.source_leaf_candidates;
        let collapse_relation_diagnostic =
            collapse_relation::build(candidates, branches, &toggle_collapse_diagnostic)?;
        let tab_drag_route_diagnostic = tab_drag_route::audit(katana_root)?;
        let layout_route_diagnostic = layout_route::audit(katana_root, candidates)?;
        Ok(Self {
            no_branch_reference_evidence,
            exact_no_action_branch,
            toggle_collapse_diagnostic,
            collapse_relation_diagnostic,
            breadcrumb_route_diagnostic: breadcrumb_route::audit(katana_root)?,
            document_update_diagnostic: document_update::audit(katana_root, candidates)?,
            scroll_lifecycle_diagnostic: scroll_lifecycle::audit(katana_root, branches)?,
            source_address_diagnostic: source_address_route::audit(katana_root, candidates)?,
            tab_drag_route_diagnostic,
            tab_group_popup_diagnostic: tab_group_popup_route::audit(katana_root, candidates)?,
            task_toggle_route_diagnostic: task_toggle_route::audit(katana_root)?,
            layout_route_diagnostic,
            file_command_route_diagnostic: file_command_route::audit(katana_root)?,
            image_ingest_route_diagnostic: image_ingest_route::audit(katana_root)?,
            preview_side_rail_diagnostic: preview_side_rail::audit(katana_root, candidates)?,
            theme_refresh_diagnostic: theme_refresh::audit(katana_root, candidates)?,
            problems_panel_diagnostic: problems_panel::audit(katana_root, candidates)?,
            workspace_search_route_diagnostic: workspace_search_route::audit(katana_root)?,
        })
    }
}

impl DiagnosticEnvelope {
    pub(super) fn collect(katana_root: &Path, captured: DiagnosticCapture) -> Result<Self, String> {
        let (branches, actions) = source_artifacts(katana_root, &captured)?;
        let requirements = RequirementAnalysis::collect(&captured, &branches)?;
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
            routes,
        })
    }
}

fn source_artifacts(
    katana_root: &Path,
    captured: &DiagnosticCapture,
) -> Result<(BranchCatalogArtifact, ActionOriginsArtifact), String> {
    let root = &captured.source.root;
    let branches = materialize_branch_catalog(root.clone(), &captured.state, &[], katana_root)?;
    let actions = materialize_action_origins(root.clone(), &captured.state);
    Ok((branches, actions))
}
