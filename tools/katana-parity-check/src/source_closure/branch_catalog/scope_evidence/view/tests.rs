use super::{BranchScopeEvidence, ValidatedScopeView};
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::{
    ValidationContext, tests::OpenFixture,
};

#[test]
fn genuine_scope_view_rejects_equal_clones_short_slice_and_not_captured() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let evidence = &fixture.binding.branch_scopes;
    let view =
        evidence.validated_view(&fixture.source, &fixture.source_bytes, &fixture.branches)?;
    /* WHY: 正式validateを通った同入力の成功後だけ、同値でも別所有の入力を直接対照する。 */
    view.require_inputs(
        evidence,
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    cloned_catalog(&view, &fixture)?;
    cloned_source(&view, &fixture)?;
    cloned_full_bytes(&view, &fixture)?;
    cloned_branches(&view, &fixture)?;
    shorter_same_start(&view, &fixture);
    not_captured(&view, &fixture);
    view.require_inputs(
        evidence,
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )
}

fn cloned_catalog(view: &ValidatedScopeView<'_, '_>, fixture: &OpenFixture) -> Result<(), String> {
    let original = &fixture.binding.branch_scopes;
    let cloned = original.clone();
    equal_value(original, &cloned)?;
    let (
        BranchScopeEvidence::Captured { catalog: first },
        BranchScopeEvidence::Captured { catalog: second },
    ) = (original, &cloned)
    else {
        return Err("genuine positive did not capture catalog".into());
    };
    assert!(!std::ptr::eq(first.as_ref(), second.as_ref()));
    different_inputs(view.require_inputs(
        &cloned,
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    ));
    Ok(())
}

fn cloned_source(view: &ValidatedScopeView<'_, '_>, fixture: &OpenFixture) -> Result<(), String> {
    let cloned = fixture.source.clone();
    equal_value(&fixture.source, &cloned)?;
    assert!(!std::ptr::eq(&fixture.source, &cloned));
    different_inputs(view.require_inputs(
        &fixture.binding.branch_scopes,
        &cloned,
        &fixture.source_bytes,
        &fixture.branches,
    ));
    Ok(())
}

fn cloned_full_bytes(
    view: &ValidatedScopeView<'_, '_>,
    fixture: &OpenFixture,
) -> Result<(), String> {
    let cloned = fixture.source_bytes.clone();
    assert!(!fixture.source_bytes.is_empty());
    assert_eq!(cloned, fixture.source_bytes);
    assert_ne!(cloned.as_ptr(), fixture.source_bytes.as_ptr());
    different_inputs(view.require_inputs(
        &fixture.binding.branch_scopes,
        &fixture.source,
        &cloned,
        &fixture.branches,
    ));
    Ok(())
}

fn cloned_branches(view: &ValidatedScopeView<'_, '_>, fixture: &OpenFixture) -> Result<(), String> {
    let cloned = fixture.branches.clone();
    equal_value(&fixture.branches, &cloned)?;
    assert!(!std::ptr::eq(&fixture.branches, &cloned));
    different_inputs(view.require_inputs(
        &fixture.binding.branch_scopes,
        &fixture.source,
        &fixture.source_bytes,
        &cloned,
    ));
    Ok(())
}

fn shorter_same_start(view: &ValidatedScopeView<'_, '_>, fixture: &OpenFixture) {
    let full = fixture.source_bytes.as_slice();
    assert!(!full.is_empty());
    let short = &full[..full.len() - 1];
    assert_eq!(full.as_ptr(), short.as_ptr());
    assert_ne!(full.len(), short.len());
    /* WHY: data pointerだけに退行した照合では通る同先頭sliceを、実境界で拒否させる。 */
    different_inputs(view.require_inputs(
        &fixture.binding.branch_scopes,
        &fixture.source,
        short,
        &fixture.branches,
    ));
}

fn not_captured(view: &ValidatedScopeView<'_, '_>, fixture: &OpenFixture) {
    let missing = BranchScopeEvidence::NotCaptured {
        reason: "direct boundary negative".into(),
    };
    assert_eq!(
        view.require_inputs(
            &missing,
            &fixture.source,
            &fixture.source_bytes,
            &fixture.branches
        ),
        Err("validated scope view requires captured evidence".into())
    );
}

fn equal_value<T: serde::Serialize>(original: &T, cloned: &T) -> Result<(), String> {
    let first = serde_json::to_vec(original).map_err(|error| error.to_string())?;
    let second = serde_json::to_vec(cloned).map_err(|error| error.to_string())?;
    assert_eq!(first, second);
    Ok(())
}

fn different_inputs(result: Result<(), String>) {
    assert_eq!(
        result,
        Err("validated scope view belongs to different immutable inputs".into())
    );
}
