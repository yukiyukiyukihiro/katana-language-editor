use super::super::super::test_support::Fixture;
use crate::source_closure::{
    branch_catalog::{cfg_scope::CfgScopeIndex, source::ParsedSpan},
    edge_model::ClosureEdge,
    fingerprint::sha256_hex,
    scan_state::ControlFlowKind,
};

pub(super) fn forge_nested(
    fixture: &mut Fixture,
    mutate: impl FnOnce(&mut ClosureEdge),
) -> Result<String, String> {
    let original_id = fixture.branch("outer::nested")?.branch_id.clone();
    let unclassified = fixture.branches.unclassified_branch_ids.clone();
    let captured = fixture
        .catalog
        .branches
        .iter_mut()
        .find(|branch| branch.branch_id == original_id)
        .ok_or("captured branch absent")?;
    mutate(&mut captured.edge);
    let edge = &captured.edge;
    let record = fixture
        .branches
        .branches
        .iter_mut()
        .find(|branch| branch.branch_id == original_id)
        .ok_or("branch record absent")?;
    let outcomes = record.outcomes.clone();
    record.symbol = edge.from_symbol.clone();
    let facts = format!(
        "{}\0{}\0{}\0{}\0{}\0{}",
        edge.from_file, edge.from_symbol, edge.span, edge.kind, record.condition, edge.id,
    );
    let id = format!("branch:{}", sha256_hex(facts.as_bytes()));
    record.branch_id = id.clone();
    captured.branch_id = id.clone();
    assert_eq!(record.outcomes, outcomes);
    fixture
        .catalog
        .branches
        .sort_by(|left, right| left.branch_id.cmp(&right.branch_id));
    fixture
        .branches
        .branches
        .sort_by(|left, right| left.branch_id.cmp(&right.branch_id));
    assert_eq!(fixture.branches.unclassified_branch_ids, unclassified);
    assert_eq!(
        fixture
            .catalog
            .branches
            .iter()
            .map(|branch| &branch.branch_id)
            .collect::<Vec<_>>(),
        fixture
            .branches
            .branches
            .iter()
            .map(|branch| &branch.branch_id)
            .collect::<Vec<_>>(),
    );
    Ok(id)
}

pub(super) fn scoped_site_matches(fixture: &Fixture, id: &str) -> Result<bool, String> {
    let edge = &fixture
        .catalog
        .branches
        .iter()
        .find(|branch| branch.branch_id == id)
        .ok_or("captured branch absent")?
        .edge;
    let source = &fixture
        .catalog
        .files
        .iter()
        .find(|file| file.path == edge.from_file)
        .ok_or("captured source absent")?
        .source_utf8;
    let scopes = CfgScopeIndex::parse(source)?;
    let span = ParsedSpan::parse(&edge.span)?;
    let kind = ControlFlowKind::parse(&edge.kind).ok_or("captured branch kind unknown")?;
    assert!(
        scopes.contains_site(kind, &span),
        "forgery must retain an exact AST kind/span site"
    );
    Ok(scopes.matches_source_edge(edge, &span))
}
