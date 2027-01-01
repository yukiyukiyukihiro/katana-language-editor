use super::{
    admission_witness::CaptureWitnessEvidence,
    reviewed_source_ranges::{self, RangePin, ReviewedRange},
};

pub(super) fn capture(witness: &CaptureWitnessEvidence) -> Vec<ReviewedRange> {
    reviewed_source_ranges::capture(witness, RANGES)
}

const TOOLBAR: (&str, &str) = (
    "crates/katana-ui/src/views/app_frame/tab_toolbar.rs",
    "sha256:a52fbd3655693a834fd61ee8a6271a3fef21319f873d71d6f9e34598cf9c8f35",
);
const PATH_LOGIC: (&str, &str) = (
    "crates/katana-ui/src/shell_logic/logic.rs",
    "sha256:74576af53b275983fdc11dccc4ce06579184839f3c40810a91c0335fa27f3115",
);
const BREADCRUMBS: (&str, &str) = (
    "crates/katana-ui/src/views/app_frame/breadcrumbs.rs",
    "sha256:e66ddf35029b6ded5f54aa372f4ce2495164ca29a4e4c279b7212048e35749d0",
);
const MENU_BUTTON: (&str, &str) = (
    "crates/katana-ui/src/widgets/menu_button/mod.rs",
    "sha256:75f19323cdebd0ec90ba610d9d99e161df72b334b09e0b36045278707e3aedc7",
);
const TREE_LOGIC: (&str, &str) = (
    "crates/katana-ui/src/views/panels/tree/logic.rs",
    "sha256:06392708e613be3fec2df30806197cb3aab2cf1f6da35d1287f247493b786c5b",
);
const EXPLORER_MENU: (&str, &str) = (
    "crates/katana-ui/src/views/panels/explorer/breadcrumb.rs",
    "sha256:dae89c84050d5413430c5b6ff237444fc8aaacde82f3e1f4abb9e3d5a24ff1ca",
);
const ACTION: (&str, &str) = (
    "crates/katana-ui/src/app/action/mod.rs",
    "sha256:e69516184484471a5e3fe8c86c3b56e579d48bb8ec0513ea4b39b56172f8dc2a",
);
const FRAME: (&str, &str) = (
    "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
    "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
);
const DISPATCH: (&str, &str) = (
    "crates/katana-ui/src/app/action/dispatch.rs",
    "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
);
const DOCUMENT_ACTION: (&str, &str) = (
    "crates/katana-ui/src/app/action/process_document.rs",
    "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
);

const RANGES: &[RangePin] = &[
    RangePin {
        role: "toolbar_active_document_and_virtual_controls",
        path: TOOLBAR.0,
        file_sha256: TOOLBAR.1,
        first_line: 46,
        last_line: 62,
        excerpt_sha256: "sha256:8762f4af3901115853f13f5b6a2449cdc1b35936bd2ace89c826767b868f644a",
    },
    RangePin {
        role: "toolbar_breadcrumb_action_origin",
        path: TOOLBAR.0,
        file_sha256: TOOLBAR.1,
        first_line: 84,
        last_line: 94,
        excerpt_sha256: "sha256:9017ffb98efab0bf0e8a0b3ab8b870413c7cb03ae4bb7cf41d29662bf7edd608",
    },
    RangePin {
        role: "toolbar_pending_host_action_and_root",
        path: TOOLBAR.0,
        file_sha256: TOOLBAR.1,
        first_line: 106,
        last_line: 120,
        excerpt_sha256: "sha256:dca3074302b29be13da4f903b94c1c727db4d2063c5da94bac1274eec8e297f2",
    },
    RangePin {
        role: "relative_path_from_workspace_root",
        path: PATH_LOGIC.0,
        file_sha256: PATH_LOGIC.1,
        first_line: 17,
        last_line: 23,
        excerpt_sha256: "sha256:30ac75fca35140597d3f009cfed2a098b4ef4f42fa3ee56069a158f8e86be9ee",
    },
    RangePin {
        role: "virtual_breadcrumb_terminal_label",
        path: BREADCRUMBS.0,
        file_sha256: BREADCRUMBS.1,
        first_line: 25,
        last_line: 37,
        excerpt_sha256: "sha256:fefe5f1f2ceb2dfea90e02cb7c9397fc079a9f29911164ca2ba0e0637d7d7227",
    },
    RangePin {
        role: "breadcrumb_workspace_and_terminal_paths",
        path: BREADCRUMBS.0,
        file_sha256: BREADCRUMBS.1,
        first_line: 38,
        last_line: 75,
        excerpt_sha256: "sha256:c5f8787763c39c22b538da1010e5d876433fff0b8a774e10de4d92a4492d82f6",
    },
    RangePin {
        role: "breadcrumb_target_path_splitting",
        path: BREADCRUMBS.0,
        file_sha256: BREADCRUMBS.1,
        first_line: 106,
        last_line: 112,
        excerpt_sha256: "sha256:78732be318d264ff2930e22038daf1e8de68f59830563e54566ac9c4390ee88b",
    },
    RangePin {
        role: "workspace_menu_candidate_and_action",
        path: BREADCRUMBS.0,
        file_sha256: BREADCRUMBS.1,
        first_line: 78,
        last_line: 104,
        excerpt_sha256: "sha256:20a0d0a3ec60e48ae1078bfa9152130a904d467fe5f74dd20f43d522194512da",
    },
    RangePin {
        role: "canonical_menu_open_wrapper",
        path: MENU_BUTTON.0,
        file_sha256: MENU_BUTTON.1,
        first_line: 10,
        last_line: 28,
        excerpt_sha256: "sha256:905430a5e374c9275249370ded01784cfb4c5e971a02daf81d2af627166c6539",
    },
    RangePin {
        role: "workspace_tree_candidate_resolution",
        path: TREE_LOGIC.0,
        file_sha256: TREE_LOGIC.1,
        first_line: 57,
        last_line: 80,
        excerpt_sha256: "sha256:6661b564d94b9e3ddaaefe30a0b621a3e1013d2dedc87186d1bbc470022a3cc6",
    },
    RangePin {
        role: "directory_recursion_and_file_action",
        path: EXPLORER_MENU.0,
        file_sha256: EXPLORER_MENU.1,
        first_line: 16,
        last_line: 36,
        excerpt_sha256: "sha256:e1661b7a409acb3e8d744487a5e6386c5b1b644c8f87c9a69c1416fcc2178c00",
    },
    RangePin {
        role: "host_pending_action_take",
        path: ACTION.0,
        file_sha256: ACTION.1,
        first_line: 54,
        last_line: 57,
        excerpt_sha256: "sha256:3fa316bb589817293ce8594e1372c3395085e4399f32420e28ca217459498174",
    },
    RangePin {
        role: "frame_dispatch_pending_action",
        path: FRAME.0,
        file_sha256: FRAME.1,
        first_line: 79,
        last_line: 84,
        excerpt_sha256: "sha256:f12a1a00f0d2c724efb9783aa430fd35fdd277966cd918d0a4e7013c0f9f9f9f",
    },
    RangePin {
        role: "host_select_document_dispatch",
        path: DISPATCH.0,
        file_sha256: DISPATCH.1,
        first_line: 35,
        last_line: 35,
        excerpt_sha256: "sha256:9b008c2cc70c03395fbbf2e57220aa8a6cbe7c855bd116c71f9957d92688c365",
    },
    RangePin {
        role: "host_select_document_callback",
        path: DOCUMENT_ACTION.0,
        file_sha256: DOCUMENT_ACTION.1,
        first_line: 148,
        last_line: 153,
        excerpt_sha256: "sha256:d8395505f4344d9a74bf2d35eeac406f59c9ecb44338e3a4f7aaee6e27987229",
    },
];

#[cfg(test)]
mod tests {
    #[test]
    fn fixed_breadcrumb_sources_match_pinned_ranges() -> Result<(), String> {
        super::reviewed_source_ranges::verify_fixed_ranges(super::RANGES)
    }
}
