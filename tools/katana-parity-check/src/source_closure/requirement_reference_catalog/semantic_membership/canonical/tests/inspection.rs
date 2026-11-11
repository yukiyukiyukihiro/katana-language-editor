use super::*;

#[test]
fn private_inspection_uses_production_raw_capture_before_role_adoption() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let f = OpenFixture::load(&context)?;
    let raw = capture_raw(
        &f.current(),
        SdkInputs {
            sdk: &f.sdk,
            archive: None,
        },
        &context,
    )?;
    let bytes = ReviewCaptureView::new(&raw).canonical_bytes()?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    assert_eq!(value["kind"], "kle.semantic-role-review-capture.private.v1");
    assert_eq!(value["passing_claimed"], false);
    assert_eq!(value["execution_performed"], false);
    assert_eq!(
        value["references"]["rows"]
            .as_array()
            .ok_or("rows missing")?
            .len(),
        145
    );
    assert!(
        !value["typed_facts"]["anchor"]["captured"]["facts"]
            .as_array()
            .ok_or("typed facts missing")?
            .is_empty()
    );
    assert!(serde_json::from_slice::<CanonicalMembershipEvidence>(&bytes).is_err());
    /* WHY: stdout保存先は親が許可したacceptance領域に限定する。 */
    println!("{}", String::from_utf8(bytes).map_err(|e| e.to_string())?);
    Ok(())
}
