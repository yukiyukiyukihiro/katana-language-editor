use crate::consumer_artifact::unicode_evidence::{REQUIRED_STAR_SCALARS, UnicodeEvidenceValidator};

#[test]
fn exact_star_evidence_requires_scalar_and_variation_selector() {
    assert_eq!(REQUIRED_STAR_SCALARS, "[11088,65039]");
    assert_ne!(REQUIRED_STAR_SCALARS, "[11088]");
}
const UNICODE_EVIDENCE: &[u8] = br#"{"schema":"kuc.unicode-color-glyph-evidence","schema_version":1,"graphemes":[{"byte_start":0,"byte_end":6,"scalar_sequence":[11088,65039]}],"ime":{"preedit_event_seen":true,"commit_event_seen":true,"preedit_scalar_sequence":[12363],"commit_scalar_sequence":[26085]},"caret":{"bounds":{"x":0,"y":0,"width":1,"height":26}},"hit_tests":[{"target":"star","query_x":10,"query_y":10,"byte_start":0,"byte_end":6}],"star":{"bounds":{"x":0,"y":0,"width":19,"height":26},"chromatic_pixel_count":1}}"#;

#[test]
fn kuc_evidence_validator_requires_complete_shape() {
    assert!(UnicodeEvidenceValidator::validate(UNICODE_EVIDENCE).is_ok());
    assert!(UnicodeEvidenceValidator::validate(br#"{"graphemes":[]}"#).is_err());
}

#[test]
fn kuc_evidence_validator_rejects_invalid_ime_scalars() -> Result<(), Box<dyn std::error::Error>> {
    for field in ["preedit_scalar_sequence", "commit_scalar_sequence"] {
        for invalid in [
            serde_json::json!([55296]),
            serde_json::json!([1114112]),
            serde_json::json!(["26085"]),
        ] {
            let mut evidence: serde_json::Value = serde_json::from_slice(UNICODE_EVIDENCE)?;
            evidence["ime"][field] = invalid;
            let result = UnicodeEvidenceValidator::validate(&serde_json::to_vec(&evidence)?);
            assert!(matches!(result, Err(error) if error.to_string().contains(field)));
        }
    }
    Ok(())
}

#[test]
fn kuc_evidence_validator_rejects_target_only_and_invalid_star_hits()
-> Result<(), Box<dyn std::error::Error>> {
    let mut evidence: serde_json::Value = serde_json::from_slice(UNICODE_EVIDENCE)?;
    evidence["hit_tests"][0]["byte_start"] = serde_json::json!(1);
    let result = UnicodeEvidenceValidator::validate(&serde_json::to_vec(&evidence)?);
    assert!(
        matches!(result, Err(error) if error.to_string().contains("invalid star hit-test range"))
    );
    evidence["hit_tests"][0] = serde_json::json!({"target": "star"});
    let result = UnicodeEvidenceValidator::validate(&serde_json::to_vec(&evidence)?);
    assert!(matches!(result, Err(error) if error.to_string().contains("byte_start")));
    Ok(())
}
