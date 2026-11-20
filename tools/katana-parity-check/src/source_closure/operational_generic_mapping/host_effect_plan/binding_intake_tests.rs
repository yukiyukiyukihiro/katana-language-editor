use std::path::Path;

use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use sha2::{Digest, Sha256};

use super::super::{HostEffectPlan, checked_plan_digest};
use super::{BindingRecord, CliOptions, read_record};

type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(in crate::source_closure::operational_generic_mapping::host_effect_plan) fn assert_issued_plan_digest_and_record_reader(
    plan: &HostEffectPlan,
) -> Result<(), String> {
    issued_plan_digest_and_record_reader(plan).map_err(|error| error.to_string())
}

fn issued_plan_digest_and_record_reader(plan: &HostEffectPlan) -> TestResult {
    let root = FixtureBuilder::root()?;
    let path = root.path().join("host-effect-plan.json");
    super::super::super::write_json(&path, plan, "host effect plan")?;
    let bytes = std::fs::read(&path)?;
    assert_eq!(bytes.last(), Some(&b'\n'));
    let independent = independent_sha256(&bytes);
    assert_ne!(independent, independent_sha256(&bytes[..bytes.len() - 1]));
    let checked_digest = checked_plan_digest(plan, &path)?;
    assert_eq!(checked_digest, independent);
    check_record_reader(root.path(), &checked_digest, &independent)?;
    std::fs::write(&path, &bytes[..bytes.len() - 1])?;
    assert!(checked_plan_digest(plan, &path).is_err());
    Ok(())
}

fn independent_sha256(bytes: &[u8]) -> String {
    let hex = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    format!("sha256:{hex}")
}

fn check_record_reader(root: &Path, checked_digest: &str, independent: &str) -> TestResult {
    let path = root.join("host-effect.json");
    let options = CliOptions::parse(&[
        "--record".into(),
        path.to_str().ok_or("record path is not UTF-8")?.into(),
    ])?;
    let record = record_reader_payload(checked_digest)?;
    super::super::super::write_json(&path, &record, "binding reader unit record")?;
    let accepted = read_record(&options, independent)?;
    assert_eq!(accepted.host_effect_plan_sha256, independent);
    for mutation in ["digest", "missing", "schema"] {
        check_reader_rejection(&options, &path, &record, independent, mutation)?;
    }
    Ok(())
}

fn record_reader_payload(digest: &str) -> Result<serde_json::Value, serde_json::Error> {
    /* WHY: 実入力の成功証跡ではなく、従来の wire unit record を reader 検査だけに使う。 */
    let raw = r#"{"schema":"kle.host-effect-binding-diagnostic.v2","run_id":"run","profile_id":"profile","profile_fingerprint":"profile-hash","source_closure_sha256":"source-hash","mapping_sha256":"mapping-hash","host_effect_plan_sha256":"plan-hash","leaf_id":"leaf","source_candidate_fingerprint":"candidate","functional_source_binding_sha256":"binding-hash"}"#;
    let mut record: serde_json::Value = serde_json::from_str(raw)?;
    record["host_effect_plan_sha256"] = digest.into();
    Ok(record)
}

fn check_reader_rejection(
    options: &CliOptions,
    path: &Path,
    original: &serde_json::Value,
    independent: &str,
    mutation: &str,
) -> TestResult {
    let (value, expected) = mutated_record(original, independent, mutation)?;
    std::fs::write(path, serde_json::to_vec(&value)?)?;
    let error = read_record(options, independent)
        .err()
        .ok_or("wire mutation was accepted")?;
    assert!(error.starts_with(expected), "{error}");
    Ok(())
}

fn mutated_record(
    original: &serde_json::Value,
    independent: &str,
    mutation: &str,
) -> Result<(serde_json::Value, &'static str), Box<dyn std::error::Error>> {
    let mut value = original.clone();
    let expected = match mutation {
        "digest" => {
            value["host_effect_plan_sha256"] = changed_digest(independent)?.into();
            "host effect binding plan digest mismatch"
        }
        "missing" => {
            let _ = value
                .as_object_mut()
                .ok_or("unit record is not an object")?
                .remove("host_effect_plan_sha256");
            "invalid host effect binding record:"
        }
        "schema" => {
            value["schema"] = "kle.host-effect-binding-diagnostic.v1".into();
            "unsupported host effect binding record schema"
        }
        _ => return Err("unexpected unit mutation".into()),
    };
    Ok((value, expected))
}

fn changed_digest(independent: &str) -> Result<String, &'static str> {
    let last = independent.chars().last().ok_or("empty digest")?;
    let changed = if last == '0' { '1' } else { '0' };
    Ok(format!(
        "{}{changed}",
        &independent[..independent.len() - 1]
    ))
}

#[test]
fn rejects_duplicate_unknown_and_missing_functional_binding_fields() -> TestResult {
    let mut value = record_reader_payload("plan-hash")?;
    let _ = value
        .as_object_mut()
        .ok_or("unit record is not an object")?
        .remove("functional_source_binding_sha256");
    assert!(serde_json::from_value::<BindingRecord>(value).is_err());
    let value = record_reader_payload("plan-hash")?;
    let record = serde_json::to_string(&value)?;
    for invalid in [
        record.replace(
            "\"run_id\":\"run\"",
            "\"run_id\":\"run\",\"run_id\":\"other\"",
        ),
        record.replace("\"run_id\":\"run\"", "\"run_id\":\"run\",\"unknown\":true"),
    ] {
        assert!(serde_json::from_str::<BindingRecord>(&invalid).is_err());
    }
    Ok(())
}
