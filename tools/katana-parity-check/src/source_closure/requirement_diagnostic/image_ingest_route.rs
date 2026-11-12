use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{SourceEvidence, SourcePin, inspect_sources};

#[derive(serde::Serialize)]
pub(super) struct ImageIngestRouteDiagnostic {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    requirement_ids: [&'static str; 2],
    sources: Vec<SourceEvidence>,
}

pub(super) fn audit(katana_root: &Path) -> Result<ImageIngestRouteDiagnostic, String> {
    let sources = inspect_sources(SOURCES, |path| read_and_verify(katana_root, path))?;
    Ok(ImageIngestRouteDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        requirement_ids: ["ingest.saved-document", "ingest.unsaved-reject"],
        sources,
    })
}
const CONTEXT: &str = "crates/katana-ui/src/views/panels/editor/context_menu_image_ingest.rs";
const FLOATING: &str = "crates/katana-ui/src/views/panels/editor/toolbar.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const INGEST: &str = "crates/katana-ui/src/app/action/image_ingest.rs";

/* WHY: 代替ダイアログと保存条件は異なる分岐にあるため、呼び出し元から保存処理までの固定位置を照合する。 */
const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: CONTEXT,
        sha256: "sha256:a85f1335c7e93d2ff9081d21e428c8524859fe06a2ee60e86ce627bdc65650b3",
        lines: &[
            (
                9,
                "if ui.button(&search.command_ingest_image_file).clicked() {",
            ),
            (13, "AppAction::IngestImageFile,"),
            (
                16,
                "if Self::clipboard_image_button(ui, &search.command_ingest_clipboard_image).clicked() {",
            ),
            (20, "AppAction::IngestClipboardImage,"),
            (26, "ui.add_enabled("),
            (
                27,
                "crate::app::action::clipboard_image::ClipboardImageOps::has_image_payload(),",
            ),
        ],
    },
    SourcePin {
        path: FLOATING,
        sha256: "sha256:c7b15699a24a1c760ec3bb1354dc940244c9826990a0833ad55d1c8028ad0c67",
        lines: &[
            (
                143,
                ".on_hover_text(I18nOps::get().search.command_ingest_image_file.clone())",
            ),
            (146, "*action = AppAction::IngestImageFile;"),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[
            (
                59,
                "AppAction::IngestImageFile => self.handle_action_ingest_image_file(),",
            ),
            (
                60,
                "AppAction::IngestClipboardImage => self.handle_action_ingest_clipboard_image(),",
            ),
        ],
    },
    SourcePin {
        path: INGEST,
        sha256: "sha256:a623d80db7232f54be0a2c33eb7f98f0a995a573ffb7e35ccfebaee28b0ce32f",
        lines: &[
            (6, "if crate::shell_ui::ShellUiOps::is_headless() {"),
            (
                7,
                "self.pending_dialog_action = Some(crate::app_state::AppAction::IngestImageFile);",
            ),
            (13, "rfd::FileDialog::new()"),
            (19, "Ok(Some(source_path)) => {"),
            (20, "let Ok(bytes) = std::fs::read(&source_path) else {"),
            (27, "self.process_image_ingest(&bytes, ext);"),
            (29, "Ok(None) => {}"),
            (30, "Err(_) => {"),
            (
                31,
                "self.pending_dialog_action = Some(crate::app_state::AppAction::IngestImageFile);",
            ),
            (
                39,
                "if !super::clipboard_image::ClipboardImageOps::has_image_payload() {",
            ),
            (
                44,
                "Ok(payload) => self.process_image_ingest(&payload.bytes, payload.extension),",
            ),
            (64, "let Some(doc) = self.state.active_document() else {"),
            (68, "if doc.path.as_os_str().is_empty() {"),
            (74, "return;"),
            (89, "if ingest_config.create_directory_if_not_exists"),
            (90, "&& let Err(e) = std::fs::create_dir_all(save_dir)"),
            (
                96,
                "if let Err(e) = std::fs::write(&dest_path, source_bytes) {",
            ),
            (103, "self.handle_action_insert_raw_markdown(&md_text);"),
            (
                104,
                "self.pending_action = crate::app_state::AppAction::RefreshExplorer;",
            ),
        ],
    },
];
