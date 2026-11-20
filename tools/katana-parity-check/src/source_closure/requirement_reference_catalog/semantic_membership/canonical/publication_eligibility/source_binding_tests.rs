use super::{CanonicalLeafBindingEvidence, ValidatedMembership};
use crate::source_closure::{
    branch_catalog::BranchScopeEvidence,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    requirement_reference_catalog::semantic_membership::canonical::{
        ValidationContext, tests::OpenFixture,
    },
    source_anchor_binding::SourceAnchorEvidence,
};

const MISSING: &str = "source reference closure was not validated";
const ORIGINAL_REASONS: [&str; 7] = [
    "canonical binding branch scopes were not captured",
    "canonical binding source anchors were not captured",
    "canonical binding has unresolved inventory rows",
    "canonical binding has unresolved or unbound T2 population",
    "canonical binding has unresolved or unbound T2 population",
    "canonical binding has unresolved or unmatched T3 population",
    "canonical binding has unresolved structured candidate population",
];

fn genuine() -> Result<(OpenFixture, ValidatedMembership), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    let checked = fixture.binding.validate_sdk_with_context(
        &fixture.source,
        &fixture.branches,
        &fixture.source_bytes,
        &sdk,
        &context,
    )?;
    let reference = checked.source_reference()?;
    reference.require_binding(&fixture.binding)?;
    let expected = fixture
        .binding
        .source_completeness_with_reference(reference)?;
    assert_eq!(
        checked.source_completeness_errors(
            &fixture.source_bytes,
            &fixture.branches,
            &fixture.binding,
        )?,
        expected
    );
    Ok((fixture, checked))
}

#[test]
fn captured_sdk_positive_precedes_final_byte_and_identity_rejections() -> Result<(), String> {
    let (fixture, checked) = genuine()?;
    assert!(
        checked
            .source_completeness_errors(b"foreign source", &fixture.branches, &fixture.binding)
            .is_err()
    );
    let mut changed = fixture.binding.clone();
    changed.semantic_memberships = super::super::CanonicalMembershipEvidence::NotCaptured {
        reason: "negative identity mutation".into(),
    };
    let error = checked
        .source_completeness_errors(&fixture.source_bytes, &fixture.branches, &changed)
        .err()
        .ok_or("foreign identity became valid")?;
    assert_eq!(
        error,
        "semantic validated membership identity differs from final manifest"
    );
    Ok(())
}

#[test]
fn missing_reference_error_retains_all_original_capture_and_population_reasons()
-> Result<(), String> {
    let (fixture, mut checked) = genuine()?;
    let mut binding = fixture.binding.clone();
    checked.reference = None;
    populate_reasons(&mut binding)?;
    assert!(!binding.t2.unresolved.is_empty() && !binding.t2.unbound_branches.is_empty());
    let error = checked
        .source_completeness_errors(&fixture.source_bytes, &fixture.branches, &binding)
        .err()
        .ok_or("missing token became valid")?;
    let mut expected = ORIGINAL_REASONS.to_vec();
    expected.push(MISSING);
    assert_eq!(error, expected.join("; "));
    assert!(checked.source_reference().is_err());
    Ok(())
}

#[test]
fn empty_forged_populations_cannot_turn_missing_reference_into_empty_success() -> Result<(), String>
{
    let (fixture, mut checked) = genuine()?;
    let mut binding = fixture.binding.clone();
    checked.reference = None;
    clear_populations(&mut binding);
    assert_eq!(binding.source_completeness_failure("probe".into()), "probe");
    assert_missing(&fixture, &checked, &binding)
}

fn assert_missing(
    fixture: &OpenFixture,
    checked: &ValidatedMembership,
    binding: &CanonicalLeafBindingEvidence,
) -> Result<(), String> {
    let error = checked
        .source_completeness_errors(&fixture.source_bytes, &fixture.branches, binding)
        .err()
        .ok_or("empty populations authorized a missing token")?;
    assert_eq!(error, MISSING);
    let branches =
        crate::source_closure::source_reference_closure::canonical_bytes(&fixture.branches)
            .map_err(|error| error.to_string())?;
    assert_eq!(
        checked
            .require_source_bytes(&fixture.source_bytes, &branches, binding)
            .err()
            .ok_or("missing token authorized final bytes")?,
        MISSING
    );
    assert!(checked.source_reference().is_err());
    Ok(())
}

fn populate_reasons(binding: &mut CanonicalLeafBindingEvidence) -> Result<(), String> {
    binding.branch_scopes = BranchScopeEvidence::NotCaptured {
        reason: "negative scope".into(),
    };
    binding.source_anchors = SourceAnchorEvidence::NotCaptured {
        reason: "negative anchor".into(),
    };
    binding
        .inventory
        .rows
        .first_mut()
        .ok_or("missing actual inventory row")?
        .unresolved
        .push("negative row".into());
    binding
        .t3
        .unmatched_requirement_binding_ids
        .push("negative T3".into());
    binding
        .structured
        .unmatched_requirement_binding_ids
        .push("negative structured".into());
    Ok(())
}

fn clear_populations(binding: &mut CanonicalLeafBindingEvidence) {
    binding.inventory.rows.clear();
    binding.t2.unresolved.clear();
    binding.t2.unbound_branches.clear();
    binding.t3.unresolved.clear();
    binding.t3.unmatched_requirement_binding_ids.clear();
    binding.structured.candidates.clear();
    binding.structured.requirement_unresolved.clear();
    binding.structured.unmatched_requirement_binding_ids.clear();
    binding.structured.zero_reference_routes.clear();
    binding.structured.unbound_branches.clear();
    binding.structured.source_action_unresolved.clear();
}
