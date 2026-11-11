use super::RangePin;

const DISPATCH: (&str, &str) = (
    "crates/katana-ui/src/app/action/dispatch_tertiary.rs",
    "sha256:115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea",
);
const EXPORT: (&str, &str) = (
    "crates/katana-ui/src/app/export.rs",
    "sha256:774324e9ffcf1589f5e327e805220248003c1dc7ee3a70aab24bd7fd536558a8",
);
const SHELL_UPDATE: (&str, &str) = (
    "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
    "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
);
const POLL: (&str, &str) = (
    "crates/katana-ui/src/app/export_poll.rs",
    "sha256:2a2d6c404ea9950ba63033505fdf70a393c4ef06df3a3bbea0a5bdbca0973edf",
);
const SHELL_TYPES: (&str, &str) = (
    "crates/katana-ui/src/shell/types.rs",
    "sha256:5663098c352d2ddd3ca54870cfb45e6c91caeb6079148672ee0afefff857a095",
);
const SHELL: (&str, &str) = (
    "crates/katana-ui/src/shell/mod.rs",
    "sha256:be013dc77f791c249336e381e387f64443f9ac3acc119af3c94a9d57babb692a",
);
const FRAME: (&str, &str) = (
    "crates/katana-ui/src/views/app_frame/ui.rs",
    "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1",
);
const STATUS: (&str, &str) = (
    "crates/katana-ui/src/views/top_bar/status_bar.rs",
    "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496",
);

pub(super) const RANGES: &[RangePin] = &[
    RangePin {
        role: "export_action_dispatch",
        path: DISPATCH.0,
        file_sha256: DISPATCH.1,
        first_line: 9,
        last_line: 9,
        excerpt_sha256: "sha256:ffad02d790c536f35141617aa4aa154991b2651625689858c4de206b3f16229b",
    },
    RangePin {
        role: "export_format_router",
        path: EXPORT.0,
        file_sha256: EXPORT.1,
        first_line: 33,
        last_line: 57,
        excerpt_sha256: "sha256:05028f2eeca4dc8295b206298e9a19afface0c175d75ea6827cd3aea6698d5f6",
    },
    RangePin {
        role: "html_export_producer",
        path: EXPORT.0,
        file_sha256: EXPORT.1,
        first_line: 90,
        last_line: 114,
        excerpt_sha256: "sha256:27e82332f9da8e2c4509cf799a50118f2735f972bf5af443812b2bb095610fe1",
    },
    RangePin {
        role: "native_export_dialog_router",
        path: EXPORT.0,
        file_sha256: EXPORT.1,
        first_line: 130,
        last_line: 176,
        excerpt_sha256: "sha256:d05104c7884a4de01e707e219fcb2ee0d34530a3716c3134601606d367bb9563",
    },
    RangePin {
        role: "deferred_export_dialog_result",
        path: SHELL_UPDATE.0,
        file_sha256: SHELL_UPDATE.1,
        first_line: 116,
        last_line: 123,
        excerpt_sha256: "sha256:6330959800a086f952192120ab412caefe96f1205d9bc697c6099493de63a74b",
    },
    RangePin {
        role: "native_tool_export_producer",
        path: POLL.0,
        file_sha256: POLL.1,
        first_line: 56,
        last_line: 60,
        excerpt_sha256: "sha256:b1ca2dfb1636465340aa4eb4f109a7c27d26fc31f051b9b666beac2c0d1cbb9d",
    },
    RangePin {
        role: "export_poll_consumption",
        path: POLL.0,
        file_sha256: POLL.1,
        first_line: 63,
        last_line: 82,
        excerpt_sha256: "sha256:0e752357a43b453fde46c6942fd786829b2610b6ed5c0058da47030473c94eec",
    },
    RangePin {
        role: "frame_polls_export",
        path: SHELL_UPDATE.0,
        file_sha256: SHELL_UPDATE.1,
        first_line: 63,
        last_line: 63,
        excerpt_sha256: "sha256:d45845e03469ba0f50372bc3f8510f56cea3f5480923365166157edca6ce77d7",
    },
    RangePin {
        role: "host_export_task_type",
        path: SHELL_TYPES.0,
        file_sha256: SHELL_TYPES.1,
        first_line: 22,
        last_line: 26,
        excerpt_sha256: "sha256:5f72d4ab262db19ae1fca5d2dc28e0a51395b05ab38d052e481b0b79ac8460e8",
    },
    RangePin {
        role: "host_empty_activity_initial_state",
        path: SHELL.0,
        file_sha256: SHELL.1,
        first_line: 50,
        last_line: 50,
        excerpt_sha256: "sha256:dc37580a0d31218e9980ccefe01660b09105189ef26c93088408580c619cdb1e",
    },
    RangePin {
        role: "host_active_filenames",
        path: FRAME.0,
        file_sha256: FRAME.1,
        first_line: 19,
        last_line: 23,
        excerpt_sha256: "sha256:b9968a1e7795cdeab3f0187a366e9f3f1019ea51229cccf13f914c517823e7cb",
    },
    RangePin {
        role: "host_forwards_active_filenames",
        path: FRAME.0,
        file_sha256: FRAME.1,
        first_line: 35,
        last_line: 41,
        excerpt_sha256: "sha256:01c062f2bd1e94a31de6bf9b1ed242ef5b5e5f55e17d98d1564066a9abad6352",
    },
    RangePin {
        role: "status_render_route",
        path: FRAME.0,
        file_sha256: FRAME.1,
        first_line: 58,
        last_line: 70,
        excerpt_sha256: "sha256:9b68fccd46bfded1f7f7aa5e82d9d5e982f6c89b522c50e689d86ca9f1502859",
    },
    RangePin {
        role: "status_activity_render_branches",
        path: STATUS.0,
        file_sha256: STATUS.1,
        first_line: 93,
        last_line: 104,
        excerpt_sha256: "sha256:7585e298faee68ed5f0659eb455c437da2e59acae5bbbe8f4da291b2589839b4",
    },
];
