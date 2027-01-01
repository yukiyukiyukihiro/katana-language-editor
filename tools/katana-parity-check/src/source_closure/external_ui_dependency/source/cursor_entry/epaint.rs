use super::{CursorSourceSpan, FIXED_EGUI_LOCK_SHA256, Pin, archive, verify_pin};
use crate::source_closure::external_ui_dependency::lock::LockPackage;
use crate::source_closure::operational_input::FIXED_KATANA_REVISION;
use serde::Serialize;

pub(in crate::source_closure::external_ui_dependency) const FIXED_ARCHIVE_SHA256: &str =
    "sha256:11863a6b2b7823010c1090ddf4706947bdda46766742def0673195cbf7ff4a73";

const GALLEY: &str = "src/text/text_layout_types.rs";
const GALLEY_SHA256: &str =
    "sha256:6581b38f7ba2c1cce598c580eb06b7a5c3cbee7ff6925ebcf9b9521801a0750e";
const CHAR_INDEX: &str = "src/text/index.rs";
const CHAR_INDEX_SHA256: &str =
    "sha256:636c88564a1b4a4d2d0bdde7b3479867758326276cad0fa80925cc7204e70313";

const PINS: &[Pin] = &[
    Pin {
        role: "epaint_galley_begin",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1230,
        last_line: 1237,
        excerpt_sha256: "sha256:05d9d181329d2dbdb6783534ea5c6d63cdb4f4f9157b8c2f2896bb3a1587ed1f",
    },
    Pin {
        role: "epaint_galley_cursor_begin_of_row",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1397,
        last_line: 1403,
        excerpt_sha256: "sha256:40cfe75de674eea96f744b191c6127d20971570383875929127d8818165a5077",
    },
    Pin {
        role: "epaint_galley_cursor_down_one_row",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1371,
        last_line: 1395,
        excerpt_sha256: "sha256:c7619c4995233bace05a7441541e0a1c0ecd78cd6ca7584fbf088c01ef9a754d",
    },
    Pin {
        role: "epaint_galley_cursor_end_of_row",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1405,
        last_line: 1411,
        excerpt_sha256: "sha256:242148524e2ceeae4033a7b41085f834bdde9fc5317042fbd23abb1dcd070924",
    },
    Pin {
        role: "epaint_galley_cursor_left_one_character",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1323,
        last_line: 1333,
        excerpt_sha256: "sha256:2d32749393dc22ff02745e5ebc4192f2e4503b62b826eac49355db65155b34fd",
    },
    Pin {
        role: "epaint_galley_cursor_right_one_character",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1335,
        last_line: 1340,
        excerpt_sha256: "sha256:86a8cd0d358014bc91b186bf6fe77a1bf2211839b1215d03475c31a2bdda4343",
    },
    Pin {
        role: "epaint_galley_cursor_up_one_row",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1346,
        last_line: 1369,
        excerpt_sha256: "sha256:69eba629ee20258e59dda521eb7d52e79d3a2cd908de4c71a4ac158442ef670e",
    },
    Pin {
        role: "epaint_galley_end",
        path: GALLEY,
        file_sha256: GALLEY_SHA256,
        first_line: 1239,
        last_line: 1253,
        excerpt_sha256: "sha256:11003dd0fc7d6ca215221ac3caa5f4c671756e7979af70e39135417276d22466",
    },
    Pin {
        role: "epaint_char_index_declaration",
        path: CHAR_INDEX,
        file_sha256: CHAR_INDEX_SHA256,
        first_line: 21,
        last_line: 31,
        excerpt_sha256: "sha256:354a33cf00def56919a9d87dfe1e03b45bae14361b63d39228d4fe7ecf39bc67",
    },
];

#[derive(Serialize)]
struct Proof {
    schema: &'static str,
    fixed_revision: &'static str,
    lock_sha256: &'static str,
    archive_sha256: &'static str,
    source_spans: Vec<CursorSourceSpan>,
}

pub(in crate::source_closure::external_ui_dependency) fn reviewed_spans() -> Vec<CursorSourceSpan> {
    PINS.iter()
        .map(|pin| CursorSourceSpan::from_pin(pin, "epaint"))
        .collect()
}

pub(in crate::source_closure::external_ui_dependency) fn proof_bytes() -> Result<Vec<u8>, String> {
    serde_json::to_vec(&Proof {
        schema: "kle.fixed-epaint-cursor-source.v1",
        fixed_revision: FIXED_KATANA_REVISION,
        lock_sha256: FIXED_EGUI_LOCK_SHA256,
        archive_sha256: FIXED_ARCHIVE_SHA256,
        source_spans: reviewed_spans(),
    })
    .map_err(|error| format!("cannot encode fixed epaint cursor proof: {error}"))
}

pub(in crate::source_closure::external_ui_dependency) fn capture(
    archive_bytes: &[u8],
    package: &LockPackage,
) -> Result<Vec<u8>, String> {
    let sources = archive::rust_sources_from_named_archive(archive_bytes, "epaint", package)?;
    for pin in PINS {
        let bytes = sources
            .get(pin.path)
            .ok_or_else(|| format!("epaint cursor source missing: {}", pin.path))?;
        verify_pin(pin, bytes)?;
    }
    proof_bytes()
}
