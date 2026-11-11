use super::{super::lock::LockPackage, archive};
use crate::source_closure::fingerprint::sha256_hex;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(in crate::source_closure) struct CursorSourceSpan {
    role: String,
    path: String,
    file_sha256: String,
    first_line: usize,
    last_line: usize,
    excerpt_sha256: String,
}

struct Pin {
    role: &'static str,
    path: &'static str,
    file_sha256: &'static str,
    first_line: usize,
    last_line: usize,
    excerpt_sha256: &'static str,
}

pub(in crate::source_closure) const CURSOR_ENTRY_ARCHIVE_SHA256: &str =
    "sha256:c977ac91dfaa651633fd9722e4ce9ccb32cda4c748b89a5cb57e504036e37c13";
pub(in crate::source_closure) const CURSOR_ENTRY_LOCK_SHA256: &str =
    "sha256:c3f6117092b3dc9ca19d1d7cab6608357bcab1164c759520803dc15282a5a49b";

const BUILDER: &str = "src/widgets/text_edit/builder.rs";
const CURSOR: &str = "src/text_selection/cursor_range.rs";
const PINS: &[Pin] = &[
    Pin {
        role: "cursor_receiver_type",
        path: BUILDER,
        file_sha256: "sha256:1c2198aa1c397d40e0e384cb6e69252822a6bdf870b8b3d9ddafb2dfd5f98cbd",
        first_line: 1029,
        last_line: 1038,
        excerpt_sha256: "sha256:ea1eccfe85cc43547e4eedbdd8b167080535afd4b1792ff82a381000c480a89a",
    },
    Pin {
        role: "cursor_receiver_initialization",
        path: BUILDER,
        file_sha256: "sha256:1c2198aa1c397d40e0e384cb6e69252822a6bdf870b8b3d9ddafb2dfd5f98cbd",
        first_line: 1062,
        last_line: 1064,
        excerpt_sha256: "sha256:b0e2120cec1a39e59d32d1f8a7da50bb7efe2d67e79c0d0366e1409f9106734f",
    },
    Pin {
        role: "cursor_invocation",
        path: BUILDER,
        file_sha256: "sha256:1c2198aa1c397d40e0e384cb6e69252822a6bdf870b8b3d9ddafb2dfd5f98cbd",
        first_line: 1093,
        last_line: 1096,
        excerpt_sha256: "sha256:4f9487e4c97fc6a3575ff0c1ec186148e0123e3dd6f1a8afdf18bd16f5d4602f",
    },
    Pin {
        role: "cursor_event_definition",
        path: CURSOR,
        file_sha256: "sha256:ba2d32c55f92c472a58ea51fa2df7798cf8dd95dbf3b9bb414fa3119edba0161",
        first_line: 172,
        last_line: 214,
        excerpt_sha256: "sha256:6975f528fd56a829211bb1b42b8a767d5750e18881302b22a6c43609104c9156",
    },
    Pin {
        role: "cursor_keyboard_dispatch",
        path: CURSOR,
        file_sha256: "sha256:ba2d32c55f92c472a58ea51fa2df7798cf8dd95dbf3b9bb414fa3119edba0161",
        first_line: 108,
        last_line: 167,
        excerpt_sha256: "sha256:53c90af790c7172c99b6ba6182b85a7c94cb948825ba172699ccd01d2b14869a",
    },
    Pin {
        role: "cursor_single_move_definition",
        path: CURSOR,
        file_sha256: "sha256:ba2d32c55f92c472a58ea51fa2df7798cf8dd95dbf3b9bb414fa3119edba0161",
        first_line: 256,
        last_line: 337,
        excerpt_sha256: "sha256:65d5022ef98fac6b0a9f8dde21c05ddf48781b782c1cd5760795ddc2aeb2dceb",
    },
];

pub(in crate::source_closure) fn reviewed_cursor_source() -> Vec<CursorSourceSpan> {
    PINS.iter().map(CursorSourceSpan::from).collect()
}

pub(in crate::source_closure::external_ui_dependency) fn capture(
    archive_bytes: &[u8],
    package: &LockPackage,
) -> Result<Vec<CursorSourceSpan>, String> {
    let sources = archive::rust_sources_from_archive(archive_bytes, package)?;
    for pin in PINS {
        let bytes = sources
            .get(pin.path)
            .ok_or_else(|| format!("cursor source missing: {}", pin.path))?;
        verify_pin(pin, bytes)?;
    }
    Ok(reviewed_cursor_source())
}

fn verify_pin(pin: &Pin, bytes: &[u8]) -> Result<(), String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let excerpt = text
        .split_inclusive('\n')
        .skip(pin.first_line - 1)
        .take(pin.last_line - pin.first_line + 1)
        .collect::<String>();
    if sha256_hex(bytes) != pin.file_sha256 || sha256_hex(excerpt.as_bytes()) != pin.excerpt_sha256
    {
        return Err(format!("fixed cursor source differs: {}", pin.role));
    }
    Ok(())
}

impl From<&Pin> for CursorSourceSpan {
    fn from(pin: &Pin) -> Self {
        Self {
            role: pin.role.into(),
            path: format!("egui/{}", pin.path),
            file_sha256: pin.file_sha256.into(),
            first_line: pin.first_line,
            last_line: pin.last_line,
            excerpt_sha256: pin.excerpt_sha256.into(),
        }
    }
}
