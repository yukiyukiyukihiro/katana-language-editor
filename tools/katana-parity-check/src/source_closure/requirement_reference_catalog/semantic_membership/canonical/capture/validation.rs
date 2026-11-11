use super::super::{
    ValidatedMembership, ValidationContext,
    admission_witness::{self, CaptureWitnessEvidence},
    identity,
    model::CanonicalMembershipEvidence,
};
use super::{
    CurrentSourceContext, SdkInputs, anchors, assemble, capture_raw, raw_from_verified_parts,
    verify_bytes,
};
use crate::source_closure::requirement_reference_catalog::embedded_inputs;

pub(in crate::source_closure) fn validate_embedded(
    current: &CurrentSourceContext<'_>,
    evidence: &CanonicalMembershipEvidence,
    context: &ValidationContext,
) -> Result<ValidatedMembership, String> {
    verify_bytes(current)?;
    let CanonicalMembershipEvidence::Captured { catalog } = evidence else {
        super::super::validate_view(evidence)?;
        return ValidatedMembership::not_captured(evidence);
    };
    context.validate_baseline(&catalog.retained_baseline)?;
    validate_embedded_sources(current, catalog)?;
    /* WHY: 検査済みのrows/metadata観測を使用する。embedded lockをSDK再生成扱いしない。 */
    let expected = expected_embedded_membership(current, catalog, context)?;
    identity::same("embedded semantic memberships", &expected, evidence)?;
    ValidatedMembership::from_verified(evidence)
}

pub(in crate::source_closure) fn validate_sdk(
    current: &CurrentSourceContext<'_>,
    evidence: &CanonicalMembershipEvidence,
    sdk: SdkInputs<'_>,
    context: &ValidationContext,
) -> Result<ValidatedMembership, String> {
    let CanonicalMembershipEvidence::Captured { catalog } = evidence else {
        return Err("SDK semantic memberships were not captured".into());
    };
    admission_witness::validate(
        &catalog.workspace_admissions.capture_witness,
        current.source,
        current.capture_input,
        Some(sdk.sdk),
    )?;
    let input = captured_input(&catalog.workspace_admissions.capture_witness);
    let sdk_current = CurrentSourceContext {
        capture_input: input,
        ..*current
    };
    let sdk = SdkInputs {
        archive: catalog
            .workspace_admissions
            .external_sources
            .as_ref()
            .map(|source| source.archive.as_slice()),
        ..sdk
    };
    let expected = assemble(capture_raw(&sdk_current, sdk, context)?, context)?;
    identity::same(
        "SDK full Catalog and semantic memberships",
        &expected,
        evidence,
    )?;
    validate_embedded(current, evidence, context)
}

fn validate_embedded_sources(
    current: &CurrentSourceContext<'_>,
    catalog: &super::super::model::CanonicalMembershipCatalog,
) -> Result<(), String> {
    let anchor_catalog = anchors(current)?;
    let anchor_bytes = identity::canonical(anchor_catalog)?;
    embedded_inputs::validate(
        &catalog.references,
        current.source,
        current.source_bytes,
        current.branches,
        current.scopes,
        anchor_catalog,
        &anchor_bytes,
    )?;
    if catalog.cargo_lock_sha256 != catalog.references.cargo_lock_sha256 {
        return Err("semantic lock metadata inconsistent".into());
    }
    admission_witness::validate(
        &catalog.workspace_admissions.capture_witness,
        current.source,
        current.capture_input,
        None,
    )
}

fn expected_embedded_membership(
    current: &CurrentSourceContext<'_>,
    catalog: &super::super::model::CanonicalMembershipCatalog,
    context: &ValidationContext,
) -> Result<CanonicalMembershipEvidence, String> {
    let raw = raw_from_verified_parts(
        current,
        catalog.references.clone(),
        catalog.workspace_admissions.capture_witness.clone(),
        catalog.workspace_admissions.external_sources.clone(),
        context,
    )?;
    assemble(raw, context)
}

fn captured_input(
    evidence: &CaptureWitnessEvidence,
) -> Option<&crate::source_closure::operational_input::SourceClosureInput> {
    match evidence {
        CaptureWitnessEvidence::Captured { witness } => Some(&witness.input),
        CaptureWitnessEvidence::NotCaptured { .. } => None,
    }
}
