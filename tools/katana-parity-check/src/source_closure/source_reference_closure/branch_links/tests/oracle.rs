#![cfg(test)]

use super::fixture::Case;
use crate::source_closure::{
    requirement_binding::reference_roles::ReviewedReferenceBindings,
    requirement_reference_catalog::semantic_membership::canonical::{
        reference_catalog_view, tests::OpenFixture,
    },
    source_reference_closure::{self as reference, SourceParents, model::ReferenceClosureV2},
    source_requirement_alias_ledger::REQUIREMENTS,
};

pub(super) fn encode(value: &impl serde::Serialize) -> Result<Vec<u8>, String> {
    serde_json::to_vec(value).map_err(|error| error.to_string())
}

pub(super) fn snapshot(fixture: &OpenFixture) -> Result<Vec<u8>, String> {
    encode(&(
        &fixture.binding,
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
        REQUIREMENTS,
    ))
}

pub(super) fn old_wire(case: &Case<'_>) -> Result<Vec<u8>, String> {
    with_parents(case, |p| {
        let checked = reference::family::capture_sdk(p, &super::parents::sdk()?)
            .map_err(|error| error.to_string())?;
        old_assemble_wire(p, &checked).map_err(|error| error.to_string())
    })
}

fn old_assemble_wire(
    p: &SourceParents<'_>,
    family: &reference::family::ValidatedFamily,
) -> Result<Vec<u8>, reference::InvalidEvidence> {
    /* WHY: 旧assembleのwire生成blockをそのまま使い、非Serialize追加fieldをoracleへ混ぜない。 */
    reference::parents::verify(p)?;
    let view = reference_catalog_view(p.semantic)?;
    let roles = ReviewedReferenceBindings::derive(p.t2, p.structured, p.sources)
        .map_err(reference::InvalidEvidence::Pin)?;
    let value = ReferenceClosureV2 {
        schema: reference::SCHEMA.into(),
        parents: reference::identity(p, &view)?,
        records: reference::solver::solve(p, &roles, &view, family)?,
    };
    reference::family::stored(&value)?;
    encode(&reference::ReferenceClosureCapture::Captured(Box::new(
        value,
    )))
    .map_err(reference::InvalidEvidence::Parent)
}

pub(super) fn with_parents<T>(
    case: &Case<'_>,
    check: impl FnOnce(&SourceParents<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let fixture = case.fixture;
    let binding = &fixture.binding;
    let scope_view = binding.branch_scopes.validated_view(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    let sources = scope_view.source_bytes();
    check(&SourceParents {
        source: &fixture.source,
        source_bytes: &fixture.source_bytes,
        branches: &fixture.branches,
        scopes: &binding.branch_scopes,
        scope_view: &scope_view,
        inventory: &binding.inventory,
        t2: &binding.t2,
        t3: &binding.t3,
        structured: &binding.structured,
        semantic: &binding.semantic_memberships,
        sources: &sources,
    })
}
