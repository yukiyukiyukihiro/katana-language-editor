use super::super::{
    ValidationContext,
    admission_witness::CaptureWitnessEvidence,
    carry_forward,
    external_facts::ExternalSourceWitness,
    identity,
    model::{
        CanonicalMembershipCatalog, CanonicalMembershipEvidence, RULE, SCHEMA, WorkspaceAdmissions,
    },
    projection, role_contract, typed_facts, workspace_admission,
};
use super::{CurrentSourceContext, RawCanonicalCapture, anchors};

#[path = "external_role_coverage.rs"]
mod external_role_coverage;
use crate::source_closure::{
    fingerprint::sha256_hex,
    operational_input::FIXED_KATANA_REVISION,
    requirement_reference_catalog::model::Catalog,
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS},
};

pub(super) fn raw_from_verified_parts(
    current: &CurrentSourceContext<'_>,
    references: Catalog,
    witness: CaptureWitnessEvidence,
    external_sources: Option<ExternalSourceWitness>,
    context: &ValidationContext,
) -> Result<RawCanonicalCapture, String> {
    let typed_facts = typed_facts::build(
        current,
        &references,
        &witness,
        external_sources.as_ref(),
        context,
    )?;
    let core_records = workspace_admission::build(current, &witness)?;
    let capture_open = capture_input_obligations(core_records.len(), &witness);
    let carry_forward_obligations =
        carry_forward::build(context, current.source, current.branches, &references)?;
    Ok(RawCanonicalCapture {
        root: current.source.root.clone(),
        root_sha256: identity::hash(&current.source.root)?,
        source_closure_sha256: sha256_hex(current.source_bytes),
        source_anchor_sha256: identity::hash(anchors(current)?)?,
        branch_scope_sha256: identity::hash(current.scopes)?,
        branch_catalog_sha256: sha256_hex(current.branch_bytes),
        references,
        workspace_admissions: WorkspaceAdmissions {
            capture_witness: witness,
            core_records,
            external_sources,
        },
        typed_facts,
        carry_forward_obligations,
        capture_open,
    })
}

fn capture_input_obligations(count: usize, witness: &CaptureWitnessEvidence) -> Vec<String> {
    let mut obligations = Vec::new();
    if count != workspace_admission::CORE.len() {
        obligations.push("canonical_core_admission_incomplete".into());
    }
    if matches!(witness, CaptureWitnessEvidence::NotCaptured { .. }) {
        obligations.push("verified_capture_input_unavailable".into());
    }
    obligations
}

pub(in crate::source_closure) fn assemble(
    mut raw: RawCanonicalCapture,
    context: &ValidationContext,
) -> Result<CanonicalMembershipEvidence, String> {
    let role_contract = role_contract::checker_owned_with_facts(&raw.typed_facts, &raw.references)?;
    let membership_view = projection::build(&raw.references, &raw.typed_facts, &role_contract)?;
    let open_obligations = collect_open_obligations(&mut raw, &membership_view)?;
    let catalog = build_catalog(CatalogParts {
        raw,
        context,
        role_contract,
        membership_view,
        open_obligations,
    })?;
    Ok(CanonicalMembershipEvidence::Captured {
        catalog: Box::new(catalog),
    })
}

fn collect_open_obligations(
    raw: &mut RawCanonicalCapture,
    membership_view: &projection::MemberView,
) -> Result<Vec<String>, String> {
    let definition = external_role_coverage::definition_obligation(
        &raw.typed_facts.external_definition,
        membership_view,
    )?;
    let invocation = external_role_coverage::invocation_obligation(
        &raw.references,
        &raw.typed_facts,
        membership_view,
    )?;
    let mut open_obligations = definition
        .into_iter()
        .chain(invocation)
        .chain(["behavior_and_execution_not_proven"])
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if membership_view.has_unreviewed_occurrences() {
        open_obligations.push("reviewed_selection_absent".into());
    }
    if raw
        .carry_forward_obligations
        .iter()
        .any(carry_forward::CarryForwardObligation::is_open)
    {
        open_obligations.push("inherited_unresolved_retained".into());
    }
    open_obligations.append(&mut raw.capture_open);
    Ok(open_obligations)
}

struct CatalogParts<'a> {
    raw: RawCanonicalCapture,
    context: &'a ValidationContext,
    role_contract: super::super::role_contract::CheckerRoleContract,
    membership_view: super::super::projection::MemberView,
    open_obligations: Vec<String>,
}

fn build_catalog(parts: CatalogParts<'_>) -> Result<CanonicalMembershipCatalog, String> {
    let hashes = catalog_hashes(&parts.raw, &parts.role_contract)?;
    Ok(CanonicalMembershipCatalog {
        schema: SCHEMA.into(),
        membership_rule_revision: RULE.into(),
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        root: parts.raw.root,
        root_sha256: parts.raw.root_sha256,
        source_closure_sha256: parts.raw.source_closure_sha256,
        source_anchor_sha256: parts.raw.source_anchor_sha256,
        branch_scope_sha256: parts.raw.branch_scope_sha256,
        branch_catalog_sha256: parts.raw.branch_catalog_sha256,
        requirements_sha256: hashes.requirements,
        alias_ledger_sha256: hashes.alias_ledger,
        fixed_revision: FIXED_KATANA_REVISION.into(),
        reference_catalog_sha256: hashes.reference_catalog,
        cargo_lock_sha256: parts.raw.references.cargo_lock_sha256.clone(),
        references: parts.raw.references,
        retained_baseline: parts.context.baseline.clone(),
        workspace_admissions: parts.raw.workspace_admissions,
        role_contract_sha256: hashes.role_contract,
        role_contract: parts.role_contract,
        typed_facts: parts.raw.typed_facts,
        membership_view: parts.membership_view,
        carry_forward_obligations: parts.raw.carry_forward_obligations,
        open_obligations: parts.open_obligations,
    })
}

struct CatalogHashes {
    requirements: String,
    alias_ledger: String,
    reference_catalog: String,
    role_contract: String,
}

fn catalog_hashes(
    raw: &RawCanonicalCapture,
    role_contract: &super::super::role_contract::CheckerRoleContract,
) -> Result<CatalogHashes, String> {
    Ok(CatalogHashes {
        requirements: sha256_hex(REQUIREMENTS.as_bytes()),
        alias_ledger: sha256_hex(ALIAS_LEDGER.as_bytes()),
        reference_catalog: identity::hash(&raw.references)?,
        role_contract: identity::hash(role_contract)?,
    })
}
