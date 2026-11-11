use super::{
    super::{
        super::{super::model::FileIdentity, model::Role},
        projection::Target,
    },
    RoleEntry,
};

#[path = "reviewed_search_roles.rs"]
mod search;
#[path = "reviewed_shortcut_roles.rs"]
mod shortcut;

const NO_CANDIDATES: &str =
    "sha256:e96eb768dd8fcdbbf3e0d98db7a11ee469161034a4cf2954d3f9f7830a1564ab";
const CURSOR_ROW: &str = "sha256:e06e52bb0e9ac771fc501498b51c3c5e0aa2baa6581e6e0183232b1abc1e57ed";
const FOCUS_ROW: &str = "sha256:b137a3618bcc2e3f276be04a3f3f3042b9cb84b3b4a42de19dc3b1bbd3fb96f5";

struct FileRole {
    requirement_id: &'static str,
    row: &'static str,
    ordinal: usize,
    occurrence: &'static str,
    targets: &'static [(&'static str, &'static str)],
}

/* WHY: 固定ソースの参照先と動作・実行の検証は別々の証跡で保持する。 */
const REVIEWED: &[FileRole] = &[
    FileRole {
        requirement_id: "text.cursor-restore",
        row: CURSOR_ROW,
        ordinal: 0,
        occurrence: "sha256:13b4652665ab8db4c6f8610774e36bfce1ef551514fbd62436b11dc258771d3e",
        targets: &[(
            "crates/katana-ui/src/views/panels/editor/text_edit.rs",
            "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71",
        )],
    },
    FileRole {
        requirement_id: "text.cursor-restore",
        row: CURSOR_ROW,
        ordinal: 2,
        occurrence: "sha256:f796124dd556d2a228dc09d7b9070e31921cf238348eaa28f5de7c544b1d2ae6",
        targets: &[(
            "crates/katana-ui/src/app/action/process_authoring.rs",
            "sha256:5fde9b2d61fe637f80f8d4ac94b189df211b8bb5abe46d505fefd782cbf43642",
        )],
    },
    FileRole {
        requirement_id: "document.dirty-refresh",
        row: "sha256:b7d7e516a3680511ea04c4c30142c797241d3bcc7d8e76af185172a58359a363",
        ordinal: 0,
        occurrence: "sha256:409ef576044bf29a58175724c9639530c4d726d8f0ffb177f8c51be87b023783",
        targets: &[(
            "crates/katana-ui/src/app/document.rs",
            "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f",
        )],
    },
    FileRole {
        requirement_id: "search.open-focus",
        row: FOCUS_ROW,
        ordinal: 0,
        occurrence: "sha256:8714bc4049f13f0c846a55d16974a14f9957dc266a38f0020aa02d9d60127dc2",
        targets: &[(
            "crates/katana-ui/src/views/app_frame/tab_toolbar.rs",
            "sha256:a52fbd3655693a834fd61ee8a6271a3fef21319f873d71d6f9e34598cf9c8f35",
        )],
    },
    FileRole {
        requirement_id: "search.open-focus",
        row: FOCUS_ROW,
        ordinal: 2,
        occurrence: "sha256:d4bdf8e9b0e5bf6a0a7a13d19eafedb4d24646ebf1a96576e2295837223f5e77",
        targets: &[
            (
                "crates/katana-ui/src/views/top_bar/search.rs",
                "sha256:ce3cbd6e5fd90eb1f8e0d90dc7b6f407e2608f28c7c1194f4d9b77a2a8f1ba5b",
            ),
            (
                "crates/katana-ui/src/views/top_bar/search_logic.rs",
                "sha256:bedb9759bf22a7f6ef913eadc6861e126d2c154640130856c13f5a61acda1d69",
            ),
        ],
    },
];

pub(super) fn entries() -> Vec<RoleEntry> {
    selections()
        .map(|selection| RoleEntry {
            row_identity: selection.row.into(),
            requirement_id: selection.requirement_id.into(),
            occurrence_identity: selection.occurrence.into(),
            ordinal: selection.ordinal,
            ordered_candidate_set_sha256: NO_CANDIDATES.into(),
            expected_candidates: Vec::new(),
            targets: selection
                .targets
                .iter()
                .map(|(path, sha256)| Target::File {
                    role: Role::File,
                    identity: FileIdentity {
                        path: (*path).into(),
                        sha256: (*sha256).into(),
                    },
                })
                .collect(),
        })
        .collect()
}

fn selections() -> impl Iterator<Item = &'static FileRole> {
    REVIEWED
        .iter()
        .chain(search::REVIEWED)
        .chain(shortcut::REVIEWED)
}

#[cfg(test)]
pub(super) fn source_paths() -> impl Iterator<Item = &'static str> {
    selections().flat_map(|item| item.targets.iter().map(|(path, _)| *path))
}
