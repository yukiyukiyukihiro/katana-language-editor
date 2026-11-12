use super::super::reviewed_source::SourcePin;

pub(super) const PATH_RESET: &str = "crates/katana-ui/src/app/document_scroll.rs";
pub(super) const PREVIEW: &str = "crates/katana-ui/src/views/layout/split.rs";
pub(super) const SHELL: &str = "crates/katana-ui/src/shell_ui/mod.rs";

pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: "crates/katana-ui/src/app/document.rs",
        sha256: "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f",
        lines: &[
            (20, "let previous_active_path = self.state.active_path();"),
            (43, "if activate {"),
            (
                46,
                "self.reset_scroll_for_new_active_path(&previous_active_path, &path);",
            ),
            (103, "if activate {"),
            (
                106,
                "self.reset_scroll_for_new_active_path(&previous_active_path, &path);",
            ),
        ],
    },
    SourcePin {
        path: PATH_RESET,
        sha256: "sha256:251a32507fceba6b7e54bfee2f6d74420b59bc4a294ab8154d2baf7fcec28c0f",
        lines: &[
            (10, "if previous.as_deref() != Some(next) {"),
            (11, "self.state.scroll.reset_for_document_change();"),
            (12, "self.state.toc.reset_for_document_change();"),
            (14, "}"),
        ],
    },
    SourcePin {
        path: "crates/katana-ui/src/state/scroll.rs",
        sha256: "sha256:5eb0a007e69325464b45b4d8d628cc066312016c11d2fa7383bfe70294b5db89",
        lines: &[
            (52, "scroll_to_line: None,"),
            (53, "toc_scroll_to_line: None,"),
            (62, "let sync_override = self.sync_override;"),
            (63, "*self = Self {"),
            (64, "sync_override,"),
            (65, "..Self::new()"),
        ],
    },
    SourcePin {
        path: "crates/katana-ui/src/state/toc.rs",
        sha256: "sha256:4d88a81bd22668e9d5b9ce0a522d3d064047327c3c44889ecc658a8be4a50ddf",
        lines: &[
            (39, "pub fn reset_for_document_change(&mut self) {"),
            (40, "*self = Self::default();"),
        ],
    },
    SourcePin {
        path: PREVIEW,
        sha256: "sha256:6d618bc5a288593326ac4ab3c61d671594359a7217cf3b6991e219a2b2807979",
        lines: &[
            (69, "if let Some(path) = active_path {"),
            (71, "PreviewContent::new("),
            (80, ".show(ui);"),
            (84, "app.state.scroll.scroll_to_line = None;"),
        ],
    },
    SourcePin {
        path: SHELL,
        sha256: "sha256:538fc8f735daf5303d2c36bd899b44a65d06bedb4732bd6da58004627ab16a79",
        lines: &[
            (110, "if !self.show_main_panels(ui, &theme_colors) {"),
            (111, "return;"),
            (127, "self.state.scroll.scroll_to_line = None;"),
            (128, "self.state.scroll.toc_scroll_to_line = None;"),
        ],
    },
];
