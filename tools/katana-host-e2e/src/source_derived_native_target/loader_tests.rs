use super::{
    SourceDerivedNativeTargetError, SourceDerivedNativeTargetRecord, validate_detached_head,
    validate_record, validate_worktree_status,
};

const DIGEST: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
const DIGEST_ONE: &str = "sha256:1111111111111111111111111111111111111111111111111111111111111111";

fn record_json() -> String {
    format!(
        r#"{{
            "schema_version":"1",
            "generated_by":"katana-source-closure-generator",
            "katana_revision":"4f6a6287c650a38633c7baeb544a92e739c68567",
            "profile_fingerprint":"{DIGEST}",
            "source_span_digest":"{DIGEST}",
            "role_digest":"{DIGEST}",
            "name_digests":["{DIGEST}"]
        }}"#
    )
}

#[test]
fn record_schema_rejects_unknown_fields() {
    let json = format!(
        "{}\n",
        record_json().replace('}', ",\"raw_role\":\"AXButton\"}")
    );
    assert!(serde_json::from_str::<SourceDerivedNativeTargetRecord>(&json).is_err());
}

#[test]
fn record_validation_requires_generator_marker_and_fixed_revision() {
    let mut record = serde_json::from_str::<SourceDerivedNativeTargetRecord>(&record_json())
        .expect("fixture record must parse");
    record.generated_by = "manual".to_owned();
    assert!(validate_record(&record).is_err());
    record.generated_by = "katana-source-closure-generator".to_owned();
    record.katana_revision = "mutable".to_owned();
    assert!(validate_record(&record).is_err());
}

#[test]
fn record_validation_accepts_sorted_distinct_locale_digests() {
    let json = record_json().replace(
        &format!("[\"{DIGEST}\"]"),
        &format!("[\"{DIGEST}\",\"{DIGEST_ONE}\"]"),
    );
    let record: SourceDerivedNativeTargetRecord =
        serde_json::from_str(&json).expect("multi-locale record");
    assert!(validate_record(&record).is_ok());
}

#[test]
fn record_validation_rejects_empty_or_duplicate_locale_digests() {
    let invalid_names = vec!["[]".to_string(), format!("[\"{DIGEST}\",\"{DIGEST}\"]")];
    for names in invalid_names {
        let json = record_json().replace(&format!("[\"{DIGEST}\"]"), &names);
        let record: SourceDerivedNativeTargetRecord =
            serde_json::from_str(&json).expect("record schema");
        assert!(validate_record(&record).is_err());
    }
}

#[test]
fn fixed_source_validation_rejects_dirty_worktrees_without_exposing_status() {
    assert!(validate_worktree_status(b"").is_ok());
    let result = validate_worktree_status(b" M secret-source.rs\n");
    assert!(matches!(
        result,
        Err(SourceDerivedNativeTargetError::SourceWorktreeDirty)
    ));
    let error = SourceDerivedNativeTargetError::SourceWorktreeDirty;
    assert!(!error.to_string().contains("secret-source.rs"));
}

#[test]
fn fixed_source_validation_requires_detached_head() {
    assert!(matches!(
        validate_detached_head(Some(0)),
        Err(SourceDerivedNativeTargetError::SourceHeadAttached)
    ));
    assert!(validate_detached_head(Some(1)).is_ok());
    assert!(matches!(
        validate_detached_head(Some(128)),
        Err(SourceDerivedNativeTargetError::SourceHeadUnavailable)
    ));
}
