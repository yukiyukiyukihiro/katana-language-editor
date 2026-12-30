#![cfg(test)]

use super::super::{Qualification, Relation};
use crate::source_closure::{
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    requirement_reference_catalog::semantic_membership::canonical::{
        ValidationContext, tests::OpenFixture,
    },
    source_reference_closure::ValidatedReferenceClosure,
};

pub(super) const RAW_UNBOUND: usize = 7659;
pub(super) const CANDIDATES: usize = 182;
const FILE_CURRENT_SITES: usize = 6;
const TEMPORARY_SITES: usize = 6;
const DIALOG_SITES: usize = 11;
pub(super) const CFG_GUARDS: usize = 114;
pub(super) const SUPPORT_SITES: usize = CFG_GUARDS + 2;
const FILE_CURRENT_INVALID_LINE: usize = 45;

pub(super) struct Case<'a> {
    pub(super) fixture: &'a OpenFixture,
    pub(super) context: &'a ValidationContext,
    pub(super) embedded: &'a ValidatedReferenceClosure,
    pub(super) reference: &'a ValidatedReferenceClosure,
}

pub(super) fn with_positive(
    check: impl FnOnce(&Case<'_>) -> Result<(), String>,
) -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let before = super::oracle::snapshot(&fixture)?;
    let embedded = fixture.validated(&context)?;
    embedded
        .source_reference()?
        .require_branch_relations(&fixture.binding)?;
    let checked = checked_sdk(&fixture, &context)?;
    let reference = checked.source_reference()?;
    reference.require_sdk()?;
    reference.require_branch_relations(&fixture.binding)?;
    assert_eq!(
        reference.branch_links.rows,
        embedded.source_reference()?.branch_links.rows
    );
    assert_eq!(
        reference.branch_links.command_sites,
        embedded.source_reference()?.branch_links.command_sites
    );
    assert_eq!(
        reference.branch_links.bound_handlers,
        embedded.source_reference()?.branch_links.bound_handlers
    );
    let case = Case {
        fixture: &fixture,
        context: &context,
        embedded: embedded.source_reference()?,
        reference,
    };
    baseline(&case)?;
    assert_eq!(before, super::oracle::snapshot(&fixture)?);
    check(&case)
}

fn checked_sdk(
    fixture: &OpenFixture, context: &ValidationContext,
) -> Result<crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidatedMembership, String>{
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    fixture.binding.validate_sdk_with_context(
        &fixture.source,
        &fixture.branches,
        &fixture.source_bytes,
        &sdk,
        context,
    )
}

pub(super) fn baseline(case: &Case<'_>) -> Result<(), String> {
    case.reference
        .require_branch_relations(&case.fixture.binding)?;
    let rows = &case.reference.branch_links.rows;
    assert_eq!(rows.len(), RAW_UNBOUND);
    const DISPATCH: usize = 12;
    const WORKSPACE_RESULT: usize = 6;
    assert_eq!(
        case.reference.branch_links.command_sites.len(),
        DISPATCH + WORKSPACE_RESULT
    );
    assert_eq!(case.fixture.binding.structured.candidates.len(), CANDIDATES);
    assert_eq!(
        rows.iter()
            .filter(
                |row| matches!(row.qualification, Qualification::ExecutionRequired { .. })
                    && case.fixture.binding.t2.unbound_branches[row.ordinal].file
                        == super::super::test_support::PATH
            )
            .count(),
        FILE_CURRENT_SITES + DIALOG_SITES + TEMPORARY_SITES
    );
    assert_eq!(
        rows.iter()
            .filter(|row| matches!(
                row.qualification,
                Qualification::TestSourceSupportOpen { .. }
            ))
            .count(),
        SUPPORT_SITES
    );
    assert!(
        rows.iter()
            .any(|row| row.qualification == Qualification::Open)
    );
    Ok(())
}

pub(super) fn execution(case: &Case<'_>) -> Result<usize, String> {
    unique(&case.reference.branch_links.rows, |row| {
        matches!(row.qualification, Qualification::ExecutionRequired { .. })
            && row.kind == "if"
            && case.fixture.binding.t2.unbound_branches[row.ordinal].file
                == super::super::test_support::PATH
            && case.fixture.binding.t2.unbound_branches[row.ordinal].span_start_line
                == FILE_CURRENT_INVALID_LINE
    })
}

pub(super) fn support(case: &Case<'_>) -> Result<usize, String> {
    unique(&case.reference.branch_links.rows, |row| {
        row.kind == "for"
            && matches!(
                row.qualification,
                Qualification::TestSourceSupportOpen { .. }
            )
    })
}

fn unique(rows: &[Relation], predicate: impl Fn(&Relation) -> bool) -> Result<usize, String> {
    let indices = rows
        .iter()
        .enumerate()
        .filter_map(|(index, row)| predicate(row).then_some(index))
        .collect::<Vec<_>>();
    match indices.as_slice() {
        [index] => Ok(*index),
        _ => Err("expected one actual branch fixture site".into()),
    }
}
