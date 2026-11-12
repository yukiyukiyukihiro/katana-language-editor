use super::super::super::reviewed_source::SourcePin;
use super::super::MUTATION;
use super::{CONTROLS, DISPATCH};

/* WHY: 操作の発生、値の反転、アクティブ文書への書き込みは離れた位置にある。 */
pub(super) const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: CONTROLS,
        sha256: "sha256:9d9dfca9e620dcfd42d3115a59a58482317f39bf2b6a857f3cf736e391b9539c",
        lines: &[
            (23, "let is_split = view_mode == ViewMode::Split;"),
            (26, "let mut split_on = is_split;"),
            (32, "if split_resp.changed() {"),
            (33, "if split_on {"),
            (
                34,
                "self.app.pending_action = AppAction::SetViewMode(ViewMode::Split);",
            ),
            (
                36,
                "self.app.pending_action = AppAction::SetViewMode(ViewMode::PreviewOnly);",
            ),
            (42, "if is_split {"),
            (
                79,
                "let (dir_icon, dir_tip, next_dir) = if dir == SplitDirection::Horizontal",
            ),
            (84, "SplitDirection::Vertical,"),
            (90, "SplitDirection::Horizontal,"),
            (105, "if resp_dir.clicked() {"),
            (
                106,
                "self.app.pending_action = AppAction::SetSplitDirection(next_dir);",
            ),
            (
                124,
                "if ui.add(btn_swap).on_hover_text(swap_tip).clicked() {",
            ),
            (126, "PaneOrder::EditorFirst => PaneOrder::PreviewFirst,"),
            (127, "PaneOrder::PreviewFirst => PaneOrder::EditorFirst,"),
            (
                129,
                "self.app.pending_action = AppAction::SetPaneOrder(new_order);",
            ),
        ],
    },
    SourcePin {
        path: DISPATCH,
        sha256: "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        lines: &[
            (
                61,
                "AppAction::SetSplitDirection(dir) => self.state.set_active_split_direction(dir),",
            ),
            (
                62,
                "AppAction::SetPaneOrder(order) => self.state.set_active_pane_order(order),",
            ),
            (
                63,
                "AppAction::SetViewMode(mode) => self.state.set_active_view_mode(mode),",
            ),
        ],
    },
    SourcePin {
        path: MUTATION,
        sha256: "sha256:afde69f660895f07a849c773586648fcfef480f53d596a31e65c5311a2f448eb",
        lines: &[
            (7, "if let Some(doc) = self.active_document() {"),
            (
                11,
                "let actual_mode = if path.to_string_lossy().starts_with(\"Katana://LinterDocs/\") {",
            ),
            (12, "ViewMode::PreviewOnly"),
            (23, "t.mode = actual_mode;"),
            (25, "self.document.tab_view_modes.push(TabViewMode {"),
            (83, "let Some(path) = self.active_path() else {"),
            (92, "t.state.direction = dir;"),
            (95, "defaults.direction = dir;"),
            (104, "let Some(path) = self.active_path() else {"),
            (113, "t.state.order = order;"),
            (116, "defaults.order = order;"),
        ],
    },
];
