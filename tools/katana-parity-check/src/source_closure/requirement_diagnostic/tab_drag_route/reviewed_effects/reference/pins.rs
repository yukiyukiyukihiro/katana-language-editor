pub(super) const CALLER_PINS: &[super::super::SourcePin] = &[
    super::super::SourcePin {
        path: super::super::super::CALLER,
        sha256: "sha256:05a53219940337651d5c337210fe05ecc8fc17b6114996292db27871e5df3c83",
        lines: &[],
    },
    super::super::SourcePin {
        path: super::super::super::WRAPPER,
        sha256: "sha256:5046c8f8cd52783cb9e9181ad420f7bd6c2010c50e435d7a5f33f7f9e9d560d9",
        lines: &[],
    },
    super::super::SourcePin {
        path: super::super::super::ROUTE,
        sha256: "sha256:dfd1e7525b2422b4ce64ab2739649dcb42c03af6b24611d5195ec5bb1f6a5026",
        lines: &[],
    },
    super::super::SourcePin {
        path: "crates/katana-ui/src/views/top_bar/tab_bar/strip_renderer.rs",
        sha256: "sha256:3fca50b3be29d3b448d713c9ad24d52b17784d331a8c7a8b4ec7af5fc0a0a72e",
        lines: &[
            (62, "if let Some(s) = res.dragged_source {"),
            (63, "*dragged_source = Some(s);"),
        ],
    },
    super::super::SourcePin {
        path: "crates/katana-ui/src/views/top_bar/tab_bar/mod.rs",
        sha256: "sha256:cf244cf50ae0144bf5e245b7856cb1e3cafe7c9b39c198c7b74c58c11bc3c6ae",
        lines: &[
            (95, "if let Some((src_idx, ghost_x)) = dragged_source {"),
            (98, "ghost_center_x: ghost_x,"),
            (103, "if let Some(a) = handler.resolve() {"),
            (104, "tab_action = Some(a);"),
        ],
    },
];

pub(super) const DISPATCH_BRIDGE: &[super::super::SourcePin] = &[
    super::super::SourcePin {
        path: "crates/katana-ui/src/views/app_frame/tab_toolbar.rs",
        sha256: "sha256:a52fbd3655693a834fd61ee8a6271a3fef21319f873d71d6f9e34598cf9c8f35",
        lines: &[
            (26, "let tab_action = crate::views::top_bar::TabBar {"),
            (37, "if let Some(a) = tab_action {"),
            (38, "app.pending_action = a;"),
        ],
    },
    super::super::SourcePin {
        path: "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
        sha256: "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
        lines: &[
            (79, "let action = self.take_action();"),
            (83, "self.process_action(ctx, action);"),
        ],
    },
    super::super::SourcePin {
        path: "crates/katana-ui/src/app/action/mod.rs",
        sha256: "sha256:e69516184484471a5e3fe8c86c3b56e579d48bb8ec0513ea4b39b56172f8dc2a",
        lines: &[
            (
                56,
                "std::mem::replace(&mut self.pending_action, AppAction::None)",
            ),
            (98, "self.dispatch_action(ctx, action);"),
        ],
    },
    super::super::SourcePin {
        path: "crates/katana-ui/src/app/action/dispatch.rs",
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[(116, "other => self.dispatch_secondary(ctx, other),")],
    },
];
