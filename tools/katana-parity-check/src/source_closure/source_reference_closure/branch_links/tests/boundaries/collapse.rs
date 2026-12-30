#![cfg(test)]

use super::super::super::test_support;
use super::super::{assertions, fixture::Case};
use crate::source_closure::{
    artifact_model::BranchRecord, requirement_diagnostic::collapse_relation,
};

const NONE_START: usize = 86;
const NONE_END: usize = 88;
const RELATION_FIELDS: &[&str] = &[
    "collapsed_branch_id",
    "active_outside_branch_id",
    "missing_active_document_branch_id",
];

pub(super) fn collapse(case: &Case<'_>) -> Result<(), String> {
    source_relation(case)?;
    no_action(case)
}

fn source_relation(case: &Case<'_>) -> Result<(), String> {
    let relation = collapse_relation::build_from_sdk(
        &case.fixture.binding.structured,
        &case.fixture.branches,
    )?;
    let matches = case
        .fixture
        .binding
        .structured
        .candidates
        .iter()
        .filter(|candidate| relation.matches_candidate(&candidate.identity_fingerprint))
        .count();
    assert_eq!(matches, 1);
    let value = serde_json::to_value(&relation).map_err(|error| error.to_string())?;
    assert_eq!(value["execution_performed"], false);
    relation_fields(case, &value)
}

fn relation_fields(case: &Case<'_>, value: &serde_json::Value) -> Result<(), String> {
    for field in RELATION_FIELDS {
        let id = value[*field]
            .as_str()
            .ok_or("missing exact collapse branch")?;
        assert_eq!(
            case.fixture
                .branches
                .branches
                .iter()
                .filter(|branch| branch.branch_id == id)
                .count(),
            1
        );
    }
    Ok(())
}

fn no_action(case: &Case<'_>) -> Result<(), String> {
    let sites = case.fixture.binding.branch_scopes.validated_branch_sites(
        &case.fixture.source,
        &case.fixture.source_bytes,
        &case.fixture.branches,
    )?;
    let branch = no_action_branch(case)?;
    let edge = sites
        .iter()
        .find(|(id, _)| *id == branch.branch_id)
        .ok_or("no-action scope missing")?
        .1;
    support_guard(case, branch, edge)?;
    assertions::claims(case, 1, "population differs", |rows| {
        let mut foreign = rows.first().ok_or("positive relations empty")?.clone();
        foreign.branch_id = branch.branch_id.clone();
        rows.push(foreign);
        Ok(1)
    })
}

fn support_guard(
    case: &Case<'_>,
    branch: &BranchRecord,
    edge: &crate::source_closure::edge_model::ClosureEdge,
) -> Result<(), String> {
    let index = super::super::fixture::support(case)?;
    let original = &case.reference.branch_links.inputs[index];
    let source = case.reference.branch_links.checked.file_current_source()?;
    let sites = super::super::super::source::byte_site::ByteSites::parse(source)?;
    let byte_site = sites
        .get(&original.edge)
        .ok_or("actual support byte site missing")?;
    let support = test_support::derive(source).map_err(|error| error.to_string())?;
    assert!(support[0].matches(&original.branch, &original.edge, Some(byte_site)));
    assert!(!support[1].matches(&original.branch, &original.edge, Some(byte_site)));
    assert!(
        !support
            .iter()
            .any(|site| site.matches(branch, edge, Some(byte_site)))
    );
    Ok(())
}

fn no_action_branch<'a>(case: &'a Case<'_>) -> Result<&'a BranchRecord, String> {
    let branches = case
        .fixture
        .branches
        .branches
        .iter()
        .filter(|branch| {
            branch.file == "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs"
                && branch.span.start_line == NONE_START
                && branch.span.end_line == NONE_END
                && branch.kind == "if_else"
        })
        .collect::<Vec<_>>();
    match branches.as_slice() {
        [branch] => Ok(*branch),
        _ => Err("exact no-action fixture missing".into()),
    }
}
