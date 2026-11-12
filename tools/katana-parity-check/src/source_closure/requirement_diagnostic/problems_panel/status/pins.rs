use super::super::super::reviewed_source::SourcePin;
use super::super::pins::{FRAME, STATE, STATUS};

pub(super) const EXPORT: &str = "crates/katana-ui/src/app/export.rs";
pub(super) const POLL: &str = "crates/katana-ui/src/app/export_poll.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: FRAME,
        sha256: "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1",
        lines: &[
            (19, "let export_filenames: Vec<String> = app"),
            (20, ".export_tasks"),
            (22, ".map(|t| t.filename.clone())"),
            (
                25,
                "let mut resolved_status_ref = app.state.layout.status_message.as_ref();",
            ),
            (
                27,
                "if let Some(err) = &app.state.config.settings_save_error {",
            ),
            (
                28,
                "settings_err_tuple = (err.clone(), crate::app_state::StatusType::Error);",
            ),
            (29, "resolved_status_ref = Some(&settings_err_tuple);"),
            (32, "let is_dirty = app.state.is_dirty();"),
            (35, "let action = Self::render_status_bar("),
        ],
    },
    SourcePin {
        path: STATUS,
        sha256: "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496",
        lines: &[
            (
                32,
                "let (msg, kind) = if let Some((msg, kind)) = self.status {",
            ),
            (
                35,
                "(crate::i18n::I18nOps::get().status.ready.as_str(), None)",
            ),
            (39, "Some(crate::app_state::StatusType::Error) => ("),
            (48, "tc.system.error_text,"),
            (51, "Some(crate::Icon::Error),"),
            (53, "Some(crate::app_state::StatusType::Warning) => {"),
            (
                54,
                "(ui.visuals().warn_fg_color, Some(crate::Icon::Warning))",
            ),
            (56, "Some(crate::app_state::StatusType::Success) => ("),
            (58, "Some(crate::Icon::Success),"),
            (60, "Some(crate::app_state::StatusType::Info) => {"),
            (61, "(ui.visuals().text_color(), Some(crate::Icon::Info))"),
            (63, "_ => (ui.visuals().text_color(), None),"),
            (
                68,
                "ui.add(i.image(crate::icon::IconSize::Medium).tint(color));",
            ),
            (
                70,
                "crate::icon::IconOps::render_str_with_icons(ui, msg, Some(color));",
            ),
            (94, "if !export_filenames.is_empty() {"),
            (96, "ui.spinner();"),
            (
                97,
                "for (i, filename) in export_filenames.iter().enumerate() {",
            ),
            (
                100,
                "&[(\"filename\", &format!(\"({}/{}) {}\", i + 1, total, filename))],",
            ),
            (105, "const DIRTY_DOT_MAX_HEIGHT: f32 = 10.0;"),
            (106, "if self.is_dirty {"),
            (108, "egui::Image::new(crate::Icon::Dot.uri())"),
        ],
    },
    SourcePin {
        path: STATE,
        sha256: "sha256:73e4ac553005116cd83b8f68577c8afd285a9cbf62bc3271f38a471826784541",
        lines: &[
            (90, "pub fn is_dirty(&self) -> bool {"),
            (
                91,
                "self.active_document().map(|d| d.is_dirty).unwrap_or(false)",
            ),
            (94, "pub fn active_document(&self) -> Option<&Document> {"),
            (96, ".active_doc_idx"),
            (97, ".and_then(|idx| self.document.open_documents.get(idx))"),
        ],
    },
    SourcePin {
        path: EXPORT,
        sha256: "sha256:774324e9ffcf1589f5e327e805220248003c1dc7ee3a70aab24bd7fd536558a8",
        lines: &[
            (99, "std::thread::spawn(move || {"),
            (106, "let _ = tx.send(result);"),
            (109, "self.export_tasks.push(ExportTask {"),
            (110, "filename,"),
            (112, "open_on_complete: true,"),
        ],
    },
    SourcePin {
        path: POLL,
        sha256: "sha256:2a2d6c404ea9950ba63033505fdf70a393c4ef06df3a3bbea0a5bdbca0973edf",
        lines: &[
            (56, "self.export_tasks.push(ExportTask {"),
            (57, "filename,"),
            (63, "fn poll_export(&mut self, ctx: &egui::Context) {"),
            (
                67,
                "for (i, task) in self.export_tasks.iter().enumerate() {",
            ),
            (68, "match task.rx.try_recv() {"),
            (70, "completed.push((i, result));"),
            (73, "has_pending = true;"),
            (
                76,
                "completed.push((i, Err(\"Export thread disconnected\".to_string())));",
            ),
            (81, "let task = self.export_tasks.remove(i);"),
            (
                95,
                "self.state.layout.status_message = Some((msg, StatusType::Success));",
            ),
            (107, "Err(error) => {"),
            (108, "let msg = crate::i18n::I18nOps::tf("),
            (109, "&crate::i18n::I18nOps::get().export.failed,"),
            (110, "&[(\"format\", &task.filename), (\"error\", &error)],"),
        ],
    },
];
