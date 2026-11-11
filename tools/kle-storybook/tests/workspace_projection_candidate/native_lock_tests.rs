use super::super::{
    TestResult,
    native_policy::{LOCK_SCHEMA, NATIVE_QNAME, NativeCredentials},
};
use super::validate;
use serde_json::{Value, json};

fn record() -> Value {
    let c = NativeCredentials::fixture();
    json!({"schema":LOCK_SCHEMA,"session_token":c.session_token,"checkout_sha":c.checkout_sha,
        "run_id":c.run_id,"run_attempt":c.run_attempt,"test_id":NATIVE_QNAME,"receipt_path":c.receipt_path})
}

#[test]
fn d2_native_lock_pure_validator_requires_exact_fields_and_invocation() -> TestResult {
    let bytes = serde_json::to_vec(&record())?;
    assert!(validate(&bytes, &NativeCredentials::fixture()).is_ok());
    for key in [
        "schema",
        "session_token",
        "checkout_sha",
        "run_id",
        "run_attempt",
        "test_id",
        "receipt_path",
    ] {
        let mut value = record();
        value[key] = json!("foreign");
        assert!(validate(&serde_json::to_vec(&value)?, &NativeCredentials::fixture()).is_err());
        let mut value = record();
        value.as_object_mut().ok_or("lock object")?.remove(key);
        assert!(validate(&serde_json::to_vec(&value)?, &NativeCredentials::fixture()).is_err());
    }
    Ok(())
}

#[test]
fn d2_native_lock_pure_validator_rejects_extra_duplicate_bool_and_float() -> TestResult {
    let mut extra = record();
    extra["extra"] = json!(true);
    assert!(validate(&serde_json::to_vec(&extra)?, &NativeCredentials::fixture()).is_err());
    for value in [json!(true), json!(1.0), json!(0)] {
        let mut record = record();
        record["run_id"] = value;
        assert!(validate(&serde_json::to_vec(&record)?, &NativeCredentials::fixture()).is_err());
    }
    let bytes = serde_json::to_string(&record())?;
    let duplicate = bytes.replacen('{', "{\"schema\":\"kle.d2.native-copy.lock.v1\",", 1);
    assert!(validate(duplicate.as_bytes(), &NativeCredentials::fixture()).is_err());
    Ok(())
}
