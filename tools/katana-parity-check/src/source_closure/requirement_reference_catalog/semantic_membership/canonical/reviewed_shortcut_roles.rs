use super::FileRole;

pub(super) const REVIEWED: &[FileRole] = &[
    FileRole {
        requirement_id: "shortcut.priority",
        row: "sha256:bf0f7b63963b8ef4292e57ce0ed2b3fe07f77c2a53bc6f423c63a2d14ba6cb14",
        ordinal: 0,
        occurrence: "sha256:8d8abf74a60dcffd3f6f4cfcf8fc6504be377566f766da2c6c1457c3ae80ca4e",
        targets: &[(
            "crates/katana-ui/src/state/shortcut_context.rs",
            "sha256:07b9ec129d4f9c691e5eb4157b5a5458cee8962a9a1c52ad04844a6c8f522f35",
        )],
    },
    FileRole {
        requirement_id: "shortcut.text-entry-reservation",
        row: "sha256:74b929a5da33348b995e6b74506f24369237984f2ff57fe0cff8aa594a497547",
        ordinal: 0,
        occurrence: "sha256:6d35a8ef5b2974d46dd2cd01f560bcd4e4460779348c7eb6fb924c794ad1d60c",
        targets: &[(
            "crates/katana-ui/src/shell_ui/shortcut_keys.rs",
            "sha256:72d260b66d3384ba05263358c3de20692f7724153d1557fcc8a0054467222870",
        )],
    },
    FileRole {
        requirement_id: "shortcut.text-entry-reservation",
        row: "sha256:74b929a5da33348b995e6b74506f24369237984f2ff57fe0cff8aa594a497547",
        ordinal: 2,
        occurrence: "sha256:841651a6a8d2cd831c29466017ebbadd0c36cfe4499ef6dd1b4ce6aabe6b11cd",
        targets: &[(
            "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs",
            "sha256:6301928e5f5b6069d18f8e68e54a6ff3ad1ff6ca50588e100950d8a113f37a8d",
        )],
    },
    FileRole {
        requirement_id: "shortcut.image-paste-exception",
        row: "sha256:1eeffc69ed0d1aaa2eed01c46f203e90d5c9a96155341e4e8041810babae521e",
        ordinal: 0,
        occurrence: "sha256:45112877b24748eb07debfd0a68c3d41c8f629cf19a3c0d0de5307d180617e1c",
        targets: &[(
            "crates/katana-ui/src/shell_ui/shortcut_keys.rs",
            "sha256:72d260b66d3384ba05263358c3de20692f7724153d1557fcc8a0054467222870",
        )],
    },
    FileRole {
        requirement_id: "shortcut.image-paste-exception",
        row: "sha256:1eeffc69ed0d1aaa2eed01c46f203e90d5c9a96155341e4e8041810babae521e",
        ordinal: 2,
        occurrence: "sha256:728417beb231ba4e0798a8a880d4f99bf0435381f5e6672311999f6aed5f92da",
        targets: &[(
            "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs",
            "sha256:6301928e5f5b6069d18f8e68e54a6ff3ad1ff6ca50588e100950d8a113f37a8d",
        )],
    },
    FileRole {
        requirement_id: "shortcut.command-inventory-family",
        row: "sha256:8dca71e7001ebc7615a2f460278a75e696ebd6f36145f597cd45c9bffe99beeb",
        ordinal: 0,
        occurrence: "sha256:df4ea1b02c5255f87a62f9b79a382245918fff2b0f8b823dd2860e723d5743f2",
        targets: &[
            (
                "crates/katana-ui/src/state/command_inventory/file_commands.rs",
                "sha256:2cde3748ffd1e2228fd4ee45e914a010e795d7ceab1781fdb60b0643e5c6ed18",
            ),
            (
                "crates/katana-ui/src/state/command_inventory/edit_commands.rs",
                "sha256:a203962783331bdd60c01773967df08827411fb06530fc345df499e64e7c9e03",
            ),
            (
                "crates/katana-ui/src/state/command_inventory/view_commands.rs",
                "sha256:f73e623798485c5e5e01ddf0cd3300590a957b1b9fe01d043715031aa7c7988a",
            ),
        ],
    },
    FileRole {
        requirement_id: "shortcut.command-inventory-family",
        row: "sha256:8dca71e7001ebc7615a2f460278a75e696ebd6f36145f597cd45c9bffe99beeb",
        ordinal: 4,
        occurrence: "sha256:163b25b8cd5fc19e4a44d66cc6b053419edbc6c2fd1081e35362aaf737f430d7",
        targets: &[(
            "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs",
            "sha256:6301928e5f5b6069d18f8e68e54a6ff3ad1ff6ca50588e100950d8a113f37a8d",
        )],
    },
];
