use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{SourceEvidence, SourcePin, inspect_sources};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

const REQUIREMENT: &str = "document.dirty-refresh";
const EDITOR: &str = "crates/katana-ui/src/views/panels/editor/ui.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const DOCUMENT: &str = "crates/katana-ui/src/app/document.rs";
const CORE_DOCUMENT: &str = "crates/katana-core/src/document.rs";
const SHELL_UPDATE: &str = "crates/katana-ui/src/shell_ui/shell_ui_update.rs";
const OUTCOMES: &[((usize, usize), &str)] = &[
    ((139, 148), "refresh_non_html_preview"),
    ((150, 152), "refresh_open_document_search"),
];

const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: EDITOR,
        sha256: "sha256:bd6d218e85f834017849b6c3c7534421f56aecc7e6dc179d3d55230fbfa2cab2",
        lines: &[
            (65, "let mut buffer = doc.buffer.clone();"),
            (
                100,
                "let horiz_response = super::text_edit::TextEditRenderer::render(",
            ),
            (102, "&mut buffer,"),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[(
            58,
            "AppAction::UpdateBuffer(c) => self.handle_update_buffer(c),",
        )],
    },
    SourcePin {
        path: DOCUMENT,
        sha256: "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f",
        lines: &[
            (126, "fn handle_update_buffer(&mut self, content: String) {"),
            (
                127,
                "let Some(idx) = self.state.document.active_doc_idx else {",
            ),
            (133, "doc.update_buffer(content.clone());"),
            (136, "if !changed {"),
            (
                139,
                "if !katana_core::workspace::TreeEntry::path_is_html(&path) {",
            ),
            (
                147,
                "self.full_refresh_preview(&path, &content, true, concurrency);",
            ),
            (150, "if self.state.search.doc_search_open {"),
            (151, "self.refresh_doc_search_matches(&content);"),
            (
                153,
                "self.state.diagnostics.last_buffer_update = Some(std::time::Instant::now());",
            ),
        ],
    },
    SourcePin {
        path: CORE_DOCUMENT,
        sha256: "sha256:9989d62a55f3149140a0faa5b9df8ca3618d6c90745c7769f5580e4484d6404c",
        lines: &[
            (
                67,
                "pub fn update_buffer(&mut self, content: impl Into<String>) {",
            ),
            (69, "if self.buffer != new {"),
            (70, "self.buffer = new;"),
            (71, "self.is_dirty = true;"),
            (72, "self.revision = self.revision.wrapping_add(1);"),
        ],
    },
    SourcePin {
        path: SHELL_UPDATE,
        sha256: "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
        lines: &[
            (166, "fn tick_diagnostics(&mut self, ctx: &egui::Context) {"),
            (170, "if elapsed > DIAGNOSTICS_DEBOUNCE_MS {"),
            (171, "self.state.diagnostics.last_buffer_update = None;"),
            (
                172,
                "if matches!(self.pending_action, crate::app_state::AppAction::None) {",
            ),
            (
                173,
                "self.pending_action = crate::app_state::AppAction::RefreshDiagnostics;",
            ),
        ],
    },
];

#[derive(serde::Serialize)]
pub(super) struct DocumentUpdateDiagnostic {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    requirement_id: &'static str,
    outcomes: Vec<HandlerOutcome>,
    sources: Vec<SourceEvidence>,
}

#[derive(serde::Serialize)]
struct HandlerOutcome {
    effect: &'static str,
    branch_id: String,
    source_candidate_fingerprint: String,
}

pub(super) fn audit(
    root: &Path,
    report: &StructuredLeafCandidatesReport,
) -> Result<DocumentUpdateDiagnostic, String> {
    let sources = inspect_sources(SOURCES, |path| read_and_verify(root, path))?;
    let outcomes = OUTCOMES
        .iter()
        .map(|&(span, effect)| outcome(report, span, effect))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(DocumentUpdateDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        requirement_id: REQUIREMENT,
        outcomes,
        sources,
    })
}

fn outcome(
    report: &StructuredLeafCandidatesReport,
    span: (usize, usize),
    effect: &'static str,
) -> Result<HandlerOutcome, String> {
    let mut candidates = report.candidates.iter().filter(|candidate| {
        let binding = &candidate.requirement_binding;
        candidate.route.action_variant == "UpdateBuffer"
            && binding.requirement_id == REQUIREMENT
            && binding.source_path == DOCUMENT
            && (binding.span_start_line, binding.span_end_line) == span
    });
    let candidate = candidates
        .next()
        .ok_or_else(|| format!("missing fixed document update handler outcome: {effect}"))?;
    if candidates.next().is_some() {
        return Err(format!(
            "duplicate fixed document update handler outcome: {effect}"
        ));
    }
    Ok(HandlerOutcome {
        effect,
        branch_id: candidate.requirement_binding.branch_id.clone(),
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
    })
}
