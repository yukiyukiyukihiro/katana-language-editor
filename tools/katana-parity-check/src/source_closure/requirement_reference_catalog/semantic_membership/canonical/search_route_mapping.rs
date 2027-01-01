use super::{SourceSnippet, Sources, find_source};
use crate::source_closure::{
    requirement_reference_catalog::semantic_membership::canonical::CanonicalMembershipEvidence,
    source_action_binding::SourceActionFact,
};

pub(in crate::source_closure) struct ReviewedSearchRoute {
    pub(in crate::source_closure) requirement_id: String,
    pub(in crate::source_closure) action: String,
    pub(in crate::source_closure) branch_ids: Vec<String>,
    pub(in crate::source_closure) definition: SourceActionFact,
    pub(in crate::source_closure) construction: SourceActionFact,
    pub(in crate::source_closure) dispatch: SourceActionFact,
}

pub(in crate::source_closure) fn reviewed_search_links(
    evidence: &CanonicalMembershipEvidence,
    sources: &Sources<'_>,
) -> Result<Vec<ReviewedSearchRoute>, String> {
    let CanonicalMembershipEvidence::Captured { catalog } = evidence else {
        return Err("search mapping requires captured semantic memberships".into());
    };
    catalog
        .typed_facts
        .search_routes
        .iter()
        .map(|route| {
            Ok(ReviewedSearchRoute {
                requirement_id: route.requirement_id.clone(),
                action: route.action.clone(),
                branch_ids: route
                    .branches
                    .iter()
                    .map(|branch| branch.branch_id.clone())
                    .collect(),
                definition: action_fact(&route.definition, sources)?,
                construction: action_fact(&route.construction, sources)?,
                dispatch: action_fact(&route.dispatch, sources)?,
            })
        })
        .collect()
}

fn action_fact(snippet: &SourceSnippet, sources: &Sources<'_>) -> Result<SourceActionFact, String> {
    let source = find_source(sources, &snippet.file.path, &snippet.file.sha256)?;
    let (start_line, start_col) = coordinate(source, snippet.syntax.span.start)?;
    let (end_line, end_col) = coordinate(source, snippet.syntax.span.end)?;
    let path = &snippet.file.path;
    Ok(SourceActionFact {
        path: path.clone(),
        sha256: snippet.file.sha256.clone(),
        span: format!("katana:{path}:{start_line}:{start_col}-{end_line}:{end_col}"),
    })
}

fn coordinate(source: &str, offset: usize) -> Result<(usize, usize), String> {
    let prefix = source
        .get(..offset)
        .ok_or("reviewed source offset is outside UTF-8 boundaries")?;
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .unwrap_or_default()
        .chars()
        .count();
    Ok((line, column))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordinate_counts_unicode_columns_and_rejects_partial_characters() -> Result<(), String> {
        let source = "あβ\n  value";
        assert_eq!(coordinate(source, "あβ".len())?, (1, 2));
        assert_eq!(coordinate(source, "あβ\n  ".len())?, (2, 2));
        assert!(coordinate(source, 1).is_err());
        assert!(coordinate(source, source.len() + 1).is_err());
        Ok(())
    }
}
