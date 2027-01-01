use super::{BranchPin, RoutePin, SnippetPin};

/* WHY: 固定要件の参照、分岐、アクションの定義・生成・振り分けを実ソースで照合済み。 */
pub(super) const ROUTES: &[RoutePin] = &[
    RoutePin {
        requirement: "workspace-search.filename-result-select",
        row: "sha256:8a10b1ce1fb8ff7893595a2e264b41fdab6ff0cf6962072464d591ba5e0c1f5f",
        occurrence: "sha256:a8349108f85a8a1872077cab77ee174e889700a65917d3e7b729dce27f7e6082",
        action: "SelectDocument",
        range_sha256: "sha256:ae181cb6e61ff64b068ef4947b664980aae23290b807d99ca958e1519e55441d",
        branches: &[
            BranchPin {
                kind: "if_else",
                first: 97,
                last: 112,
                lines_sha256: "sha256:ca20b1b2b787263a10fc46c0a2510fd212ecdd80503b000f2d7abcf8bcaeef6e",
                condition_sha256: "sha256:43cacd90df748ca71853c35690c4287f55a02ccf6c0e15a15f27f325f171621c",
            },
            BranchPin {
                kind: "for_body",
                first: 99,
                last: 111,
                lines_sha256: "sha256:8a35876585ac673d3907f81844f7c6e29a79b2653268fbf41a9b8570f3b6f81d",
                condition_sha256: "sha256:e2da84d1579d0e57f6fd97df79a250c408e4ce8db6a056d27dec02f233c18dac",
            },
            BranchPin {
                kind: "if_then",
                first: 108,
                last: 110,
                lines_sha256: "sha256:ad2763f6e2b744cbc65444781aba3a511a509a314ec304a429950bd3a00a7d36",
                condition_sha256: "sha256:4ea1c23db1bcc510648a6490e40a37cde6fc1a37f1afde11b7b1f084ddffa9b1",
            },
        ],
        definition: SnippetPin {
            path: "crates/katana-ui/src/app_action_types.rs",
            file_sha256: "sha256:aa8ba0dd7834c1040c946675d89491262bcafbd2e73756a2eca2d27d1fba78e5",
            start: 683,
            end: 706,
            sha256: "sha256:01e710b2b9a51574172c5f9ee69f9ebdf22fcd90d77d3ddfc9b88fe597148e50",
        },
        construction: SnippetPin {
            path: "crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs",
            file_sha256: "sha256:7567891b6c28feaa8db8cf82c6e1d70ac0d270f0ccae9342baf98b142f8cc503",
            start: 4178,
            end: 4223,
            sha256: "sha256:a2523955c257e8054fef64ff70036fb02af26aa89010fa7479c69b16beb973a2",
        },
        dispatch: SnippetPin {
            path: "crates/katana-ui/src/app/action/dispatch.rs",
            file_sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
            start: 1535,
            end: 1605,
            sha256: "sha256:bafa0f1842d9843f3735dbecb10d0714020b382062add3d2cdb45e2c43058c29",
        },
    },
    RoutePin {
        requirement: "workspace-search.markdown-result-jump",
        row: "sha256:6302c2bbc3b94629ef8929c379e3bc1c7598cb730800fe38deeea42a97d67280",
        occurrence: "sha256:0663c246c51bc9b5ec7f583ee4c129e2198f17839f51048857b41366221b18f2",
        action: "SelectDocumentAndJump",
        range_sha256: "sha256:f9c0aad8c6538fbaf08f032d16480b7e61c2375cd48136a1b5120462493516d8",
        branches: &[
            BranchPin {
                kind: "if_else",
                first: 89,
                last: 119,
                lines_sha256: "sha256:807669cf3128be77b38651533743fff2de6583b55cc197609345b602d447cddd",
                condition_sha256: "sha256:adb0785eae6c6676d5398e207b4252e346c0aec55a5118d2e9243f76a7a36c53",
            },
            BranchPin {
                kind: "for_body",
                first: 91,
                last: 118,
                lines_sha256: "sha256:de4cc792ea9a3a7854ac32a048c9db768211591da93d1c6d58ee24a37521088a",
                condition_sha256: "sha256:2cc3a28105a14084f978e0902e88191ec4f73d60734aa1fc026c66c896b05c7c",
            },
            BranchPin {
                kind: "if_then",
                first: 110,
                last: 116,
                lines_sha256: "sha256:476e09b2c9caf94c92f115d961cb750ed6a55f402a6631eb976f0db142d67044",
                condition_sha256: "sha256:38bf0ff03e522188a7d832f300bfb79f9d382a2a47d3df6980b68ec16c5bc16e",
            },
        ],
        definition: SnippetPin {
            path: "crates/katana-ui/src/app_action_types.rs",
            file_sha256: "sha256:aa8ba0dd7834c1040c946675d89491262bcafbd2e73756a2eca2d27d1fba78e5",
            start: 712,
            end: 829,
            sha256: "sha256:af54b4a8d2304449bba06b1a29611b2b7b1189432984d84d2ee8ea9ef53d75e0",
        },
        construction: SnippetPin {
            path: "crates/katana-ui/src/views/modals/search_tabs/md_tab.rs",
            file_sha256: "sha256:3c54db203c0c44bf65d228623859afcda56eb8dca4ee548ae81a1821f0362d27",
            start: 5227,
            end: 5507,
            sha256: "sha256:3bb10f276b1e25185e5a1c449e888b308e493d3af615239f0da0c9d6c932ec63",
        },
        dispatch: SnippetPin {
            path: "crates/katana-ui/src/app/action/dispatch.rs",
            file_sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
            start: 1618,
            end: 1792,
            sha256: "sha256:32b7e1118b7f64a8916b798ecc78bc64593ed978b31d1653bbf050f745c2f674",
        },
    },
];
