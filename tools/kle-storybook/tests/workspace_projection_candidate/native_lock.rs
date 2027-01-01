use super::native_policy::{LOCK_SCHEMA, NATIVE_QNAME, NativeCredentials};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct LockRecord {
    schema: String,
    session_token: String,
    checkout_sha: String,
    run_id: u64,
    run_attempt: u64,
    test_id: String,
    receipt_path: String,
}

pub(super) fn validate(bytes: &[u8], credentials: &NativeCredentials) -> Result<(), String> {
    let record: LockRecord = serde_json::from_slice(bytes)
        .map_err(|_| "native lock JSON schema/type mismatch".to_owned())?;
    let receipt = credentials
        .receipt_path
        .to_str()
        .ok_or("receipt path is not UTF-8")?;
    if record.schema != LOCK_SCHEMA
        || record.session_token != credentials.session_token
        || record.checkout_sha != credentials.checkout_sha
        || record.run_id != credentials.run_id
        || record.run_attempt != credentials.run_attempt
        || record.test_id != NATIVE_QNAME
        || record.receipt_path != receipt
    {
        return Err("native lock does not belong to this invocation".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "native_lock_tests.rs"]
mod tests;
