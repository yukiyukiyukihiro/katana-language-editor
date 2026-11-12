use serde::Serialize;

use super::super::fixed_source;
use crate::source_closure::fingerprint::sha256_hex;

pub(super) type Span = (&'static str, usize, usize);

#[derive(Serialize)]
pub(super) struct SourceRange {
    role: &'static str,
    source_path: &'static str,
    source_sha256: &'static str,
    start_line: usize,
    end_line: usize,
    source_excerpt_sha256: String,
}

pub(super) fn ranges(
    sources: &[(&str, &str, &str)],
    path: &'static str,
    sha: &'static str,
    spans: &[Span],
) -> Result<Vec<SourceRange>, String> {
    let lines = fixed_source(sources, path, sha)?
        .lines()
        .collect::<Vec<_>>();
    spans
        .iter()
        .map(|&(role, start, end)| {
            let excerpt = lines
                .get(start - 1..end)
                .ok_or_else(|| format!("reviewed source span missing: {path}:{start}"))?;
            Ok(SourceRange {
                role,
                source_path: path,
                source_sha256: sha,
                start_line: start,
                end_line: end,
                source_excerpt_sha256: sha256_hex(excerpt.join("\n").as_bytes()),
            })
        })
        .collect()
}
