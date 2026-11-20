#![cfg(test)]

use super::super::*;
use crate::source_closure::{
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    requirement_reference_catalog::semantic_membership::canonical::{
        ValidationContext, tests::OpenFixture,
    },
    source_requirement_alias_ledger::REQUIREMENTS,
    static_command::FamilyContext,
};

pub(super) const EXECUTION_SITES: usize = 6;
pub(super) struct Case {
    pub(super) branch: BranchRecord,
    pub(super) edge: ClosureEdge,
    pub(super) bytes: SyntaxEvidence,
    pub(super) source: String,
    pub(super) node: usize,
}

pub(super) fn with_positive(
    check: impl FnOnce(&mut ValidatedFamilyCd, &[Case]) -> Result<(), String>,
) -> Result<(), String> {
    let validation = ValidationContext::new()?;
    let fixture = OpenFixture::load(&validation)?;
    let view = fixture.binding.branch_scopes.validated_view(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    let sources = view.source_bytes();
    let branch_bytes = serde_json::to_vec(&fixture.branches).map_err(|error| error.to_string())?;
    let context = FamilyContext {
        source: &fixture.source,
        source_bytes: &fixture.source_bytes,
        branches: &fixture.branches,
        branch_bytes: &branch_bytes,
        t2: &fixture.binding.t2,
        t3: &fixture.binding.t3,
        structured: &fixture.binding.structured,
        requirements: REQUIREMENTS.as_bytes(),
        sources: &sources,
    };
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    let mut checked = super::super::super::derive_sdk(&sdk, &context)?;
    let cases = cases(&checked, &fixture, &view)?;
    baseline(&checked, &cases)?;
    check(&mut checked, &cases)
}

fn cases(
    checked: &ValidatedFamilyCd,
    fixture: &OpenFixture,
    view: &crate::source_closure::branch_catalog::ValidatedScopeView<'_, '_>,
) -> Result<Vec<Case>, String> {
    let program = super::super::super::links::program(&checked.evidence.programs, PROGRAM)?;
    let mut cases = Vec::new();
    for (id, edge) in view.branch_sites() {
        if edge.from_file != PATH || edge.from_symbol != SYMBOL {
            continue;
        }
        let Some(kind) = branch_kind(&edge.kind) else {
            continue;
        };
        cases.push(capture_case(checked, fixture, program, id, edge, kind)?);
    }
    assert_eq!(cases.len(), EXECUTION_SITES);
    Ok(cases)
}

fn capture_case(
    checked: &ValidatedFamilyCd,
    fixture: &OpenFixture,
    program: &SourceProgram,
    id: &str,
    edge: &ClosureEdge,
    kind: NodeKind,
) -> Result<Case, String> {
    let branch = exact_branch(fixture, id)?;
    let node = legacy::ast::only(
        program
            .nodes
            .iter()
            .filter(|node| is_branch_node(node, branch, program, kind))
            .collect(),
        "direct join node",
    )?;
    let bytes = bytes(checked.file_current_source()?, node)?;
    Ok(Case {
        branch: branch.clone(),
        edge: edge.clone(),
        bytes,
        source: node.site.file_sha256.clone(),
        node: node.id,
    })
}

fn is_branch_node(
    node: &ProgramNode,
    branch: &BranchRecord,
    program: &SourceProgram,
    kind: NodeKind,
) -> bool {
    /* WHY: 同じreturn本文でも別branchなので、認証済み行spanとtyped ownerまで照合する。 */
    node.kind == kind
        && node.raw.trim() == branch.condition
        && node.site.path == branch.file
        && node.site.resolved_owner == program.method.resolved_owner
        && node.site.start_line == branch.span.start_line
        && node.site.end_line == branch.span.end_line
        && program
            .nodes
            .get(node.id)
            .is_some_and(|captured| std::ptr::eq(captured, node))
}

fn exact_branch<'a>(fixture: &'a OpenFixture, id: &str) -> Result<&'a BranchRecord, String> {
    legacy::ast::only(
        fixture
            .branches
            .branches
            .iter()
            .filter(|branch| branch.branch_id == id)
            .collect(),
        "direct join branch",
    )
}

pub(super) fn bytes(source: &str, node: &ProgramNode) -> Result<SyntaxEvidence, String> {
    let raw = source
        .get(node.site.bytes.start..node.site.bytes.end)
        .ok_or("direct join genuine byte range missing")?;
    assert_eq!(raw, node.raw);
    assert_eq!(sha256_hex(raw.as_bytes()), node.site.excerpt_sha256);
    Ok(SyntaxEvidence {
        span: node.site.bytes.clone(),
        raw: raw.into(),
        sha256: node.site.excerpt_sha256.clone(),
    })
}

pub(super) fn baseline(checked: &ValidatedFamilyCd, cases: &[Case]) -> Result<(), String> {
    let view = index::FileCurrentView::new(checked)?;
    assert_eq!(cases.len(), EXECUTION_SITES);
    for case in cases {
        assert!(
            view.identity(&case.branch, &case.edge, Some(&case.bytes), &case.source)?
                .is_some()
        );
    }
    Ok(())
}

pub(super) fn then_case(cases: &[Case]) -> Result<&Case, String> {
    cases
        .iter()
        .find(|case| case.edge.kind == "if_then")
        .ok_or("genuine Then case missing".into())
}

pub(super) fn error<T>(result: Result<T, String>, semantic: &str) {
    assert!(result.is_err(), "new direct join accepted mutation");
    if let Err(error) = result {
        assert!(error.contains(semantic), "{error:?}");
    }
}
