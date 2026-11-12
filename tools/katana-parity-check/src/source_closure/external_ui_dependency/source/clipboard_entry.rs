use serde::Serialize;

use super::{super::lock::LockPackage, archive};
use crate::source_closure::fingerprint::sha256_hex;

const BUILDER: &str = "src/widgets/text_edit/builder.rs";
const CONTEXT: &str = "src/context.rs";
const BUILDER_RANGES: &[(&str, usize, usize)] = &[
    ("copy_unless_password", 1073, 1077),
    ("copy_selected_text", 1097, 1102),
    ("copy_and_delete_selected_text", 1103, 1112),
    ("replace_selection_from_paste", 1113, 1127),
];
const CONTEXT_RANGES: &[(&str, usize, usize)] = &[("clipboard_output_command", 1683, 1685)];

#[derive(Serialize)]
pub(in crate::source_closure) struct ClipboardSourceProof {
    registry_version: String,
    registry_archive_sha256: String,
    ranges: Vec<ClipboardSourceRange>,
}

#[derive(Serialize)]
struct ClipboardSourceRange {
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
) -> Result<ClipboardSourceProof, String> {
    let sources = archive::rust_sources_from_archive(archive_bytes, package)?;
    let mut ranges = Vec::new();
    for (path, specs) in [(BUILDER, BUILDER_RANGES), (CONTEXT, CONTEXT_RANGES)] {
        let bytes = sources
            .get(path)
            .ok_or_else(|| format!("fixed clipboard source is missing: {path}"))?;
        ranges.extend(source_ranges(path, bytes, specs)?);
    }
    Ok(ClipboardSourceProof {
        registry_version: package.version.clone(),
        registry_archive_sha256: sha256_hex(archive_bytes),
        ranges,
    })
}

fn source_ranges(
    path: &'static str,
    bytes: &[u8],
    specs: &[(&'static str, usize, usize)],
) -> Result<Vec<ClipboardSourceRange>, String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let lines = text.split_inclusive('\n').collect::<Vec<_>>();
    let source_sha256 = sha256_hex(bytes);
    specs
        .iter()
        .map(|&(role, first_line, last_line)| {
            let excerpt = lines
                .get(first_line - 1..last_line)
                .ok_or_else(|| format!("fixed clipboard source span missing: {role}"))?
                .concat();
            Ok(ClipboardSourceRange {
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
