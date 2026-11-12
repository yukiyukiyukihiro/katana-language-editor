use super::{Path, SourceEvidence, inspect_sources, read_and_verify};
use crate::source_closure::requirement_diagnostic::reviewed_source::SourcePin;

const BACK_TO_TOP_THRESHOLD: u16 = 400;

const PINS: &[SourcePin] = &[
    SourcePin {
        path: "crates/katana-ui/src/views/panels/preview/content.rs",
        sha256: "sha256:ae219423baacf63f243a10ad562abc4248945db3cc722359c2653177601eb04b",
        lines: &[
            (8, "const BACK_TO_TOP_THRESHOLD: f32 = 400.0;"),
            (28, "if preview.has_document_surface() {"),
            (39, "if preview.has_html_browser() {"),
            (60, "if preview.scroll_request == Some(0) {"),
            (61, "forced_offset = Some(0.0);"),
            (62, "preview.scroll_request = None;"),
            (
                82,
                "scroll_area = scroll_area.vertical_scroll_offset(offset);",
            ),
            (168, "let scroll_offset = output.inner.state.offset.y;"),
            (
                169,
                "let show_back_to_top = scroll_offset > BACK_TO_TOP_THRESHOLD;",
            ),
            (170, "PreviewLogicOps::render_floating_buttons("),
            (173, "show_back_to_top,"),
        ],
    },
    SourcePin {
        path: "crates/katana-ui/src/views/panels/preview/logic.rs",
        sha256: "sha256:7320b5f323c630e823e37c127561dcc977120fdd8e0f828decb07041d71496d8",
        lines: &[
            (135, "_action: &mut AppAction,"),
            (180, "if show_back_to_top {"),
            (189, ".clicked()"),
            (191, "preview.scroll_request = Some(0);"),
        ],
    },
];

#[derive(serde::Serialize)]
pub(super) struct BackToTopRoute {
    requirement_id: &'static str,
    sources: Vec<SourceEvidence>,
    scroll_offset_must_exceed: u16,
    requested_offset: u16,
    request_cleared_on_apply: bool,
    app_action_emitted: bool,
}

pub(super) fn audit(root: &Path) -> Result<BackToTopRoute, String> {
    let sources = inspect_sources(PINS, |path| read_and_verify(root, path))?;
    Ok(BackToTopRoute {
        requirement_id: "preview.back-to-top",
        sources,
        scroll_offset_must_exceed: BACK_TO_TOP_THRESHOLD,
        requested_offset: 0,
        request_cleared_on_apply: true,
        app_action_emitted: false,
    })
}
