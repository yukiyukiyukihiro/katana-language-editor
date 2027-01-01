use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{RoutePin, SourceEvidence, SourcePin, inspect_sources};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

const UPDATE: &str = "crates/katana-ui/src/shell_ui/shell_ui_update.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const REFRESH: &str = "crates/katana-ui/src/app/action/refresh_content.rs";
const IDLE_ROUTE: RoutePin = RoutePin {
    requirement: "preview.diagram-cache-refresh.theme-idle",
    action: "RefreshDiagrams",
    binding_path: UPDATE,
    branch_lines: (161, 163),
    construction_lines: (162, 162),
    dispatch_path: DISPATCH,
    dispatch_lines: (78, 78),
};

const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: UPDATE,
        sha256: "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
        lines: &[
            (160, "self.cached_theme = Some(theme_colors.clone());"),
            (161, "if matches!(self.pending_action, AppAction::None) {"),
            (162, "self.pending_action = AppAction::RefreshDiagrams;"),
            (163, "}"),
            (164, "}"),
            (166, "fn tick_diagnostics(&mut self, ctx: &egui::Context) {"),
            (
                173,
                "self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;",
            ),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[(
            78,
            "AppAction::RefreshDiagrams => self.handle_action_refresh_diagrams(ctx),",
        )],
    },
    SourcePin {
        path: REFRESH,
        sha256: "sha256:98c5200a0364f80f55df0b9300838a440c9adf1a756dbb3d092fb14d18117a7d",
        lines: &[
            (
                79,
                "katana_platform::cache::DefaultCacheService::default().clear_diagram_cache();",
            ),
            (80, "ctx.forget_all_images();"),
            (92, "self.reset_preview_caches(ctx);"),
            (
                93,
                "let Some(doc) = self.state.active_document_mut() else {",
            ),
            (94, "return;"),
            (
                105,
                "self.full_refresh_preview(&path, &src, true, concurrency);",
            ),
        ],
    },
];

#[derive(serde::Serialize)]
pub(super) struct ThemeRefreshDiagnostic {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    idle_requirement: &'static str,
    idle_source_candidate_fingerprint: String,
    pending_action_preservation_requirement: &'static str,
    no_active_document_requirement: &'static str,
    sources: Vec<SourceEvidence>,
}

pub(super) fn audit(
    root: &Path,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<ThemeRefreshDiagnostic, String> {
    let sources = inspect_sources(SOURCES, |path| read_and_verify(root, path))?;
    let idle = IDLE_ROUTE.candidate(candidates)?;
    Ok(ThemeRefreshDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        idle_requirement: IDLE_ROUTE.requirement,
        idle_source_candidate_fingerprint: idle.identity_fingerprint.clone(),
        pending_action_preservation_requirement: "preview.diagram-cache-refresh.theme-pending",
        no_active_document_requirement: "preview.diagram-cache-refresh.no-active-document",
        sources,
    })
}
