use super::{
    Anchor, COLLAPSE_ACTIVE_CASE, COLLAPSE_ACTIVE_FALLBACK_ANCHOR, FIXED_KATANA_REVISION,
    FunctionalSourceBinding, HEADER_ANCHOR, SCHEMA, SourceAnchor,
};

pub(in crate::source_closure) fn matches_active_collapse_binding(
    bytes: &[u8],
    planned_header: (&str, usize, usize, &str),
) -> Result<bool, String> {
    let binding: FunctionalSourceBinding =
        serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    let Some(header) = unique_anchor(&binding.source, &HEADER_ANCHOR) else {
        return Ok(false);
    };
    Ok(binding.schema == SCHEMA
        && binding.case == COLLAPSE_ACTIVE_CASE
        && binding.katana_revision == FIXED_KATANA_REVISION
        && planned_header
            == (
                header.path.as_str(),
                header.start_line,
                header.end_line,
                header.source_sha256.as_str(),
            )
        && unique_anchor(&binding.source, &COLLAPSE_ACTIVE_FALLBACK_ANCHOR).is_some())
}

fn unique_anchor<'a>(source: &'a [SourceAnchor], expected: &Anchor) -> Option<&'a SourceAnchor> {
    let mut matches = source.iter().filter(|anchor| {
        anchor.path == expected.path
            && anchor.start_line == expected.start_line
            && anchor.end_line == expected.end_line
    });
    let anchor = matches.next()?;
    matches.next().is_none().then_some(anchor)
}
