use serde::Serialize;

use super::super::fixed_source;
use crate::source_closure::{
    fingerprint::sha256_hex, structured_leaf_candidates::StructuredLeafCandidate,
};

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

/* WHY: 同じ構文の別要件への結び付けは、このURL経路の固定ソース証拠を変えない。 */
pub(super) fn source_route_digest(candidate: &StructuredLeafCandidate) -> Result<String, String> {
    let route = &candidate.route;
    let bytes = serde_json::to_vec(&(
        &candidate.requirement_binding,
        &route.action_variant,
        &route.definition,
        &route.construction,
        &route.dispatch,
        &route.dispatch_variant_pattern,
        &route.branch_span_precision,
    ))
    .map_err(|error| error.to_string())?;
    Ok(sha256_hex(&bytes))
}
