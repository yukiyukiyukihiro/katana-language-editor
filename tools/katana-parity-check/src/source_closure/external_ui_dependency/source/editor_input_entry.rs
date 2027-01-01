use std::collections::BTreeMap;

use serde::Serialize;

use super::{super::lock::LockPackage, archive};
use crate::source_closure::fingerprint::sha256_hex;

const BUILDER: &str = "src/widgets/text_edit/builder.rs";
const CONTEXT: &str = "src/context.rs";
const EVENT: &str = "src/data/input/event.rs";
const IME: &str = "src/data/input/ime_event.rs";
const TEXT_BUFFER: &str = "src/widgets/text_edit/text_buffer.rs";
const TEXT_CURSOR_STATE: &str = "src/text_selection/text_cursor_state.rs";
const BUILDER_RANGES: &[(&str, usize, usize)] = &[
    ("copy_unless_password", 1073, 1077),
    ("copy_selected_text", 1097, 1102),
    ("copy_and_delete_selected_text", 1103, 1112),
    ("replace_selection_from_paste", 1113, 1127),
];
const CONTEXT_RANGES: &[(&str, usize, usize)] = &[("clipboard_output_command", 1683, 1685)];
const IME_BUILDER_RANGES: &[(&str, usize, usize)] = &[
    ("multiline_buffer_and_default_limit", 123, 153),
    ("ime_owner_and_focus", 538, 555),
    ("forward_ime_events_to_editor", 565, 586),
    ("publish_changed_response", 810, 812),
    ("event_handler_buffer_and_options", 1042, 1057),
    ("ime_dispatch_owner_guard", 1221, 1221),
    ("clear_prior_composition", 1247, 1252),
    ("ignore_empty_without_composition", 1270, 1279),
    ("reject_line_separator", 1280, 1288),
    ("preedit_selection_and_active_range", 1289, 1307),
    ("commit_text_and_caret", 1308, 1317),
    ("delete_surrounding_characters", 1318, 1323),
    ("commit_cursor_and_report_change", 1330, 1341),
    ("retain_cursor_and_undo_state", 1355, 1364),
];
const EVENT_RANGES: &[(&str, usize, usize)] = &[("ime_event_payload", 122, 122)];
const IME_RANGES: &[(&str, usize, usize)] = &[("ime_event_variants", 15, 32)];
const TEXT_BUFFER_RANGES: &[(&str, usize, usize)] = &[
    ("text_buffer_insert_with_character_caret", 78, 93),
    ("text_buffer_delete_selection", 120, 130),
    ("string_buffer_insertion", 243, 260),
    ("string_buffer_deletion", 262, 274),
];
const TEXT_CURSOR_RANGES: &[(&str, usize, usize)] =
    &[("character_to_utf8_byte_boundary", 276, 283)];

type Span = (&'static str, usize, usize);
type SourceSpans = (&'static str, &'static [Span]);

const CLIPBOARD_SOURCES: &[SourceSpans] = &[(BUILDER, BUILDER_RANGES), (CONTEXT, CONTEXT_RANGES)];
const IME_SOURCES: &[SourceSpans] = &[
    (BUILDER, IME_BUILDER_RANGES),
    (EVENT, EVENT_RANGES),
    (IME, IME_RANGES),
    (TEXT_BUFFER, TEXT_BUFFER_RANGES),
    (TEXT_CURSOR_STATE, TEXT_CURSOR_RANGES),
];

pub(in crate::source_closure) struct EditorInputRegistryProof {
    pub(in crate::source_closure) clipboard: RegistryInputSourceProof,
    pub(in crate::source_closure) ime: RegistryInputSourceProof,
}

#[derive(Serialize)]
pub(in crate::source_closure) struct RegistryInputSourceProof {
    registry_version: String,
    registry_archive_sha256: String,
    ranges: Vec<RegistryInputSourceRange>,
}

#[derive(Serialize)]
struct RegistryInputSourceRange {
    role: &'static str,
    path: &'static str,
    source_sha256: String,
    first_line: usize,
    last_line: usize,
    excerpt_sha256: String,
}

pub(in crate::source_closure::external_ui_dependency) fn capture(
    archive_bytes: &[u8],
    package: &LockPackage,
) -> Result<EditorInputRegistryProof, String> {
    let sources = archive::rust_sources_from_archive(archive_bytes, package)?;
    let archive_sha256 = sha256_hex(archive_bytes);
    Ok(EditorInputRegistryProof {
        clipboard: source_proof(package, &archive_sha256, &sources, CLIPBOARD_SOURCES)?,
        ime: source_proof(package, &archive_sha256, &sources, IME_SOURCES)?,
    })
}

fn source_proof(
    package: &LockPackage,
    archive_sha256: &str,
    sources: &BTreeMap<String, Vec<u8>>,
    spans: &[SourceSpans],
) -> Result<RegistryInputSourceProof, String> {
    let mut ranges = Vec::new();
    for &(path, specs) in spans {
        let bytes = sources
            .get(path)
            .ok_or_else(|| format!("fixed editor input source is missing: {path}"))?;
        ranges.extend(source_ranges(path, bytes, specs)?);
    }
    Ok(RegistryInputSourceProof {
        registry_version: package.version.clone(),
        registry_archive_sha256: archive_sha256.into(),
        ranges,
    })
}

fn source_ranges(
    path: &'static str,
    bytes: &[u8],
    specs: &[Span],
) -> Result<Vec<RegistryInputSourceRange>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let lines = text.split_inclusive('\n').collect::<Vec<_>>();
    let source_sha256 = sha256_hex(bytes);
    specs
        .iter()
        .map(|&(role, first_line, last_line)| {
            let excerpt = lines
                .get(first_line - 1..last_line)
                .ok_or_else(|| format!("fixed editor input source span missing: {role}"))?
                .concat();
            Ok(RegistryInputSourceRange {
                role,
                path,
                source_sha256: source_sha256.clone(),
                first_line,
                last_line,
                excerpt_sha256: sha256_hex(excerpt.as_bytes()),
            })
        })
        .collect()
}
