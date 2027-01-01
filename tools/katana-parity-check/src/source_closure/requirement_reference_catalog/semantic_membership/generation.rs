use std::{fs, path::Path};

use super::super::{generation, model::Catalog};
use super::{
    input, ledger,
    model::{Diagnostic, OpenObligation, RULE, SCHEMA},
    projection, retention, supplemental,
};
use crate::source_closure::{
    fingerprint::sha256_hex, fixed_reference::SdkSourceRoot, operational_cli::CliOptions,
};

pub(super) fn reconstruct(options: &CliOptions) -> Result<Diagnostic, String> {
    let sdk = SdkSourceRoot::open(Path::new(options.one("katana-repo")?))?;
    let (closure, closure_bytes, anchors, anchor_bytes) = generation::inputs(options)?;
    supplemental::reject_admission(&closure)?;
    let references = generation::build(&closure, &closure_bytes, &anchor_bytes, &anchors, &sdk)?;
    let reference_bytes = fs::read(options.one("reference-catalog")?)
        .map_err(|error| format!("read v1 reference catalog: {error}"))?;
    let submitted: Catalog = serde_json::from_slice(&reference_bytes)
        .map_err(|error| format!("invalid v1 reference catalog: {error}"))?;
    if generation::canonical(&submitted)? != reference_bytes
        || generation::canonical(&references)? != reference_bytes
    {
        return Err("v1 reference cache differs from independent SDK reconstruction".into());
    }
    let baseline_bytes = fs::read(options.one("baseline-diagnostic")?)
        .map_err(|error| format!("read baseline diagnostic: {error}"))?;
    assemble(
        references,
        &reference_bytes,
        &baseline_bytes,
        input::registry(options)?,
        &sdk,
    )
}

pub(super) fn assemble(
    references: Catalog,
    reference_bytes: &[u8],
    baseline_bytes: &[u8],
    registry: input::RegistryObservation,
    sdk: &SdkSourceRoot,
) -> Result<Diagnostic, String> {
    let retained_baseline = retention::build(baseline_bytes)?;
    let checker_ledger = ledger::checker_owned();
    ledger::verify(&checker_ledger)?;
    let memberships = projection::rows(&references, sdk)?;
    Ok(Diagnostic {
        schema: SCHEMA.into(),
        membership_rule_revision: RULE.into(),
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        reference_catalog_sha256: sha256_hex(reference_bytes),
        references,
        checker_ledger_sha256: sha256_hex(&generation::canonical(&checker_ledger)?),
        checker_ledger,
        registry,
        retained_baseline,
        memberships,
        supplemental_sources: supplemental::observe(sdk)?,
        open_obligations: vec![
            OpenObligation::TypedAnchorIdentityNotCaptured,
            OpenObligation::TypedExternalIdentityNotCaptured,
            OpenObligation::TypedEnumConstructionTestIdentityNotCaptured,
            OpenObligation::CanonicalAdmissionOutsideClosure,
            OpenObligation::BehaviorAndExecutionNotProven,
            OpenObligation::InheritedUnresolvedRetained,
        ],
    })
}
