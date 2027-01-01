use std::path::Path;

use super::{BranchCatalogArtifact, RequirementAnalysis};
use crate::source_closure::requirement_diagnostic::{
    breadcrumb_route::{self, BreadcrumbDiagnostic},
    collapse_relation::{self, CollapseRelationDiagnostic},
    document_update::{self, DocumentUpdateDiagnostic},
    exact_no_action_branch::{ExactNoActionBranchEvidence, capture_exact_no_action_branch},
    file_command_route::{self, FileCommandRouteDiagnostic},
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
    workspace_search_route::{self, WorkspaceSearchRouteDiagnostic},
};

#[derive(serde::Serialize)]
pub(super) struct RouteDiagnostics {
    #[serde(flatten)]
    branch: BranchDiagnostics,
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
    pub(super) fn collect(
        root: &Path,
        branches: &BranchCatalogArtifact,
        requirements: &RequirementAnalysis,
    ) -> Result<Self, String> {
        let branch = BranchDiagnostics::collect(root, branches, requirements)?;
        let candidates = &requirements.source_leaf_candidates;
        Ok(Self {
            branch,
            breadcrumb_route_diagnostic: breadcrumb_route::audit(root)?,
            document_update_diagnostic: document_update::audit(root, candidates)?,
            scroll_lifecycle_diagnostic: scroll_lifecycle::audit(root, branches)?,
            source_address_diagnostic: source_address_route::audit(root, candidates)?,
            tab_drag_route_diagnostic: tab_drag_route::audit(root)?,
            tab_group_popup_diagnostic: tab_group_popup_route::audit(root, candidates)?,
            task_toggle_route_diagnostic: task_toggle_route::audit(root)?,
            layout_route_diagnostic: layout_route::audit(root, candidates)?,
            file_command_route_diagnostic: file_command_route::audit(root)?,
            image_ingest_route_diagnostic: image_ingest_route::audit(root)?,
            preview_side_rail_diagnostic: preview_side_rail::audit(root, candidates)?,
            theme_refresh_diagnostic: theme_refresh::audit(root, candidates)?,
            problems_panel_diagnostic: problems_panel::audit(root, branches, candidates)?,
            workspace_search_route_diagnostic: workspace_search_route::audit(root)?,
        })
    }
}

#[derive(serde::Serialize)]
struct BranchDiagnostics {
    no_branch_reference_evidence: NoBranchReferenceEvidence,
    exact_no_action_branch: ExactNoActionBranchEvidence,
    toggle_collapse_diagnostic: ToggleCollapseDiagnostic,
    collapse_relation_diagnostic: CollapseRelationDiagnostic,
}

impl BranchDiagnostics {
    fn collect(
        root: &Path,
        branches: &BranchCatalogArtifact,
        requirements: &RequirementAnalysis,
    ) -> Result<Self, String> {
        let no_branch_reference_evidence =
            build_no_branch_reference_evidence(root, &requirements.all_bindings.unresolved)?;
        let exact_no_action_branch = capture_exact_no_action_branch(root, branches)?;
        let toggle_collapse_diagnostic = toggle_collapse::audit(root)?;
        let collapse_relation_diagnostic = collapse_relation::build(
            &requirements.source_leaf_candidates,
            branches,
            &toggle_collapse_diagnostic,
        )?;
        Ok(Self {
            no_branch_reference_evidence,
            exact_no_action_branch,
            toggle_collapse_diagnostic,
            collapse_relation_diagnostic,
        })
    }
}
