use super::*;

#[test]
fn sdk_embedded_reentry_decodes_once_per_operation_and_never_in_pure_projector()
-> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    assert_eq!(context.decode_count(), 1);
    let before = super::super::validation_context::observed_decodes();
    f.binding
        .validate_sdk_authenticated(&f.source, &f.branches, &f.source_bytes, &f.sdk)?;
    assert_eq!(
        super::super::validation_context::observed_decodes(),
        before + 1
    );
    let before = super::super::validation_context::observed_decodes();
    f.binding.validate_sdk_with_context(
        &f.source,
        &f.branches,
        &f.source_bytes,
        &f.sdk,
        &context,
    )?;
    f.validated(&context)?;
    f.validated(&context)?;
    f.binding.project_leafs(&f.branches)?;
    assert_eq!(super::super::validation_context::observed_decodes(), before);
    let other = ValidationContext::new()?;
    assert_eq!(other.decode_count(), 1);
    assert_eq!(
        super::super::validation_context::observed_decodes(),
        before + 1
    );
    Ok(())
}
