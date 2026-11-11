use std::collections::{BTreeMap, BTreeSet};

use super::ValidatedSources;
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::{
        record, scope_evidence::model::ScopeCatalog, source::ParsedSpan,
        syntax_sites::SourceSiteKey,
    },
};

pub(super) fn validate(
    catalog: &ScopeCatalog,
    source: &SourceClosureArtifact,
    branches: &BranchCatalogArtifact,
    sources: &ValidatedSources<'_>,
) -> Result<(), String> {
    let actual_branches = actual_branches(catalog, branches)?;
    let expected_sites = expected_sites(sources);
    let actual_sites = validate_captured_branches(catalog, source, &actual_branches, sources)?;
    if actual_sites != expected_sites {
        return Err("branch scope catalog omits or invents authenticated AST sites".into());
    }
    Ok(())
}

fn actual_branches<'a>(
    catalog: &ScopeCatalog,
    branches: &'a BranchCatalogArtifact,
) -> Result<BTreeMap<&'a str, &'a crate::source_closure::artifact_model::BranchRecord>, String> {
    let expected_ids = branches
        .branches
        .iter()
        .map(|branch| branch.branch_id.as_str())
        .collect::<BTreeSet<_>>();
    let ids = catalog
        .branches
        .iter()
        .map(|branch| branch.branch_id.as_str())
        .collect::<Vec<_>>();
    if ids != expected_ids.iter().copied().collect::<Vec<_>>()
        || expected_ids.len() != branches.branches.len()
    {
        return Err(
            "branch scope catalog has added/missing/duplicate/reordered branch records".into(),
        );
    }
    Ok(branches
        .branches
        .iter()
        .map(|branch| (branch.branch_id.as_str(), branch))
        .collect::<BTreeMap<_, _>>())
}

fn expected_sites(sources: &ValidatedSources<'_>) -> BTreeSet<(String, SourceSiteKey)> {
    sources
        .iter()
        .flat_map(|(path, (_, scopes))| {
            scopes
                .source_sites()
                .into_iter()
                .map(move |site| ((*path).to_owned(), site))
        })
        .collect()
}

fn validate_captured_branches(
    catalog: &ScopeCatalog,
    source: &SourceClosureArtifact,
    actual_branches: &BTreeMap<&str, &crate::source_closure::artifact_model::BranchRecord>,
    sources: &ValidatedSources<'_>,
) -> Result<BTreeSet<(String, SourceSiteKey)>, String> {
    let mut edge_ids = BTreeSet::new();
    let mut actual_sites = BTreeSet::new();
    for captured in &catalog.branches {
        if !edge_ids.insert(&captured.edge.id) {
            return Err("branch scope catalog reuses a source edge".into());
        }
        let actual = actual_branches
            .get(captured.branch_id.as_str())
            .ok_or("branch scope branch missing")?;
        let (text, scopes) = sources
            .get(captured.edge.from_file.as_str())
            .ok_or("branch scope source file missing")?;
        let mut expected = record::from_edge(&captured.edge, &source.profiles, text, scopes)
            .map_err(|error| format!("branch scope metadata differs from authenticated AST/profile reconstruction: {}: {error}", captured.branch_id))?;
        /* WHY: source/profile証拠は、別契約の意味分類outcomeを認定しない。 */
        expected.outcomes = actual.outcomes.clone();
        if serde_json::to_value(&expected).map_err(|error| error.to_string())?
            != serde_json::to_value(actual).map_err(|error| error.to_string())?
        {
            return Err(format!(
                "branch scope metadata differs from authenticated AST/profile reconstruction: {}",
                captured.branch_id
            ));
        }
        actual_sites.insert(captured_source_site(captured)?);
    }
    Ok(actual_sites)
}

fn captured_source_site(
    captured: &crate::source_closure::branch_catalog::scope_evidence::model::ScopedBranch,
) -> Result<(String, SourceSiteKey), String> {
    let span = ParsedSpan::parse(&captured.edge.span)?;
    Ok((
        captured.edge.from_file.clone(),
        SourceSiteKey {
            kind: captured.edge.kind.clone(),
            span: (
                span.start_line,
                span.start_column,
                span.end_line,
                span.end_column,
            ),
            symbol: captured.edge.from_symbol.clone(),
            label: captured.edge.to_symbol.clone(),
        },
    ))
}
