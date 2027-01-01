use super::FileRole;

pub(super) const REVIEWED: &[FileRole] = &[
    FileRole {
        requirement_id: "context.reference-reject",
        row: "sha256:587db38104f4e48ef79981783bb5b80253206b1f7d3fa4c95132382c5ebb3fa4",
        ordinal: 0,
        occurrence: "sha256:113cba607ac7df6d7ae16595008a565c18ab03d154e7d13c55496541933599e6",
        targets: &[(
            "crates/katana-ui/src/views/panels/editor/context_menu.rs",
            "sha256:e0613bd3e64035b678445cd9bad7b823040ee73ceb41892f0e983ef7852e7d5f",
        )],
    },
    FileRole {
        requirement_id: "context.reference-reject",
        row: "sha256:587db38104f4e48ef79981783bb5b80253206b1f7d3fa4c95132382c5ebb3fa4",
        ordinal: 2,
        occurrence: "sha256:5236412954133915fe28fc8348adb1e49fea2e1a2dbfa11af6c77f8d10f8cf3f",
        targets: &[(
            "crates/katana-ui/src/app/action/process_authoring.rs",
            "sha256:5fde9b2d61fe637f80f8d4ac94b189df211b8bb5abe46d505fefd782cbf43642",
        )],
    },
    FileRole {
        requirement_id: "search.query-filter",
        row: "sha256:5128e2c5f22564a4d8c90254f1c2570c1b9aaa37012b2df7e8d2da2249aafa05",
        ordinal: 0,
        occurrence: "sha256:f637fc27816071b9b8b981661080ccd94b094ed680b6af38950bf55934c4264f",
        targets: &[(
            "crates/katana-ui/src/app/doc_search.rs",
            "sha256:729b2d0d1bf060f0faf0533712a554fc7d393e3edf19f7989fcda4b467a6155c",
        )],
    },
    FileRole {
        requirement_id: "search.next-wrap",
        row: "sha256:5aa23298e149954f5c04d08dec9b88dae3f4b83bae7826567bfe4f23df1fffde",
        ordinal: 0,
        occurrence: "sha256:a84a3b76d40e72c0d48eb71c38b036bf3d45217ba3b583ea5d3333138261e3ae",
        targets: &[(
            "crates/katana-ui/src/app/doc_search.rs",
            "sha256:729b2d0d1bf060f0faf0533712a554fc7d393e3edf19f7989fcda4b467a6155c",
        )],
    },
    FileRole {
        requirement_id: "search.previous-wrap",
        row: "sha256:05b7014d9ef344de84da768d3149fa1e32469785aa46d5222630d284246224f9",
        ordinal: 0,
        occurrence: "sha256:bfab3d32b7cbc10a22f008c749dc40131389322407705418fdd525979d58081e",
        targets: &[(
            "crates/katana-ui/src/app/doc_search.rs",
            "sha256:729b2d0d1bf060f0faf0533712a554fc7d393e3edf19f7989fcda4b467a6155c",
        )],
    },
    FileRole {
        requirement_id: "search.zero-result",
        row: "sha256:0df1b457467f4d10bea5a5f197ecccd316c861b545acf1b8ff017990aa21f453",
        ordinal: 0,
        occurrence: "sha256:291defeeeca5be5131603e8c077d3220921da543009145b931f765a5b8dfacd4",
        targets: &[(
            "crates/katana-ui/src/views/top_bar/search.rs",
            "sha256:ce3cbd6e5fd90eb1f8e0d90dc7b6f407e2608f28c7c1194f4d9b77a2a8f1ba5b",
        )],
    },
    FileRole {
        requirement_id: "search.escape-close",
        row: "sha256:223b3b6efe2b09e35568b5fea166944182af6f6a5fcad43b902ce4c6c3b0a2a2",
        ordinal: 0,
        occurrence: "sha256:ebcfbb57ad80e1e53a2fc40fecff724bf73741675f3f747e9b613720dd0a4871",
        targets: &[(
            "crates/katana-ui/src/views/top_bar/search_logic.rs",
            "sha256:bedb9759bf22a7f6ef913eadc6861e126d2c154640130856c13f5a61acda1d69",
        )],
    },
    FileRole {
        requirement_id: "preview.side-rail.search-toggle",
        row: "sha256:4a6abade2a7276e08237f3d67a74cc1e9e1d97eb0ae99e59d0f9139058a9855f",
        ordinal: 0,
        occurrence: "sha256:245fd1187afa064b3c524f047a5b62dd352f6523931fde272cffa21411a90c3c",
        targets: &[(
            "crates/katana-ui/src/views/panels/preview/side_panels.rs",
            "sha256:beb505ee951fc7ec2c28e0a5f66f2390aeec67b3b0e3618313a64c5a424a1e6f",
        )],
    },
    FileRole {
        requirement_id: "preview.side-rail.search-toggle",
        row: "sha256:4a6abade2a7276e08237f3d67a74cc1e9e1d97eb0ae99e59d0f9139058a9855f",
        ordinal: 2,
        occurrence: "sha256:0b41ee574594dc639da28fd7ce2f48e4eae2720e58550d130bce817eedacb693",
        targets: &[(
            "crates/katana-ui/src/app/action/dispatch_secondary.rs",
            "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
        )],
    },
];
