#![cfg(test)]

use super::super::{
    assertions,
    fixture::{self, Case},
    oracle,
};
mod bytes;

pub(super) fn metadata(case: &Case<'_>) -> Result<(), String> {
    let relation = &case.reference.branch_links.rows[fixture::execution(case)?];
    let index = case
        .fixture
        .branches
        .branches
        .iter()
        .position(|branch| branch.branch_id == relation.branch_id)
        .ok_or("actual branch missing")?;
    let mutations: &[fn(&mut crate::source_closure::artifact_model::BranchRecord)] = &[
        |branch| branch.branch_id.push('x'),
        |branch| branch.file.push('x'),
        |branch| branch.kind.push('x'),
        |branch| branch.symbol.push('x'),
        |branch| branch.condition.push('x'),
        |branch| branch.source_excerpt_sha256.push('x'),
        |branch| branch.span.start_line += 1,
        |branch| branch.span.end_line += 1,
    ];
    for mutation in mutations {
        branch_mutation(case, index, mutation)?;
    }
    bytes::metadata(case)
}

fn branch_mutation(
    case: &Case<'_>,
    index: usize,
    mutation: &fn(&mut crate::source_closure::artifact_model::BranchRecord),
) -> Result<(), String> {
    fixture::baseline(case)?;
    let mut branches = case.fixture.branches.clone();
    mutation(&mut branches.branches[index]);
    assert_ne!(
        oracle::encode(&branches)?,
        oracle::encode(&case.fixture.branches)?
    );
    assertions::error(
        case.fixture.binding.branch_scopes.validated_branch_sites(
            &case.fixture.source,
            &case.fixture.source_bytes,
            &branches,
        ),
        "branch scope",
    )
}
