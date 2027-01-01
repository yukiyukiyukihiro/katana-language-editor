use super::{fixture, run};
use crate::source_closure::fingerprint::sha256_raw_hex;
use serde_json::{Value, json};
use std::fs;

#[test]
fn rejects_zero_serial_before_any_previous_frame() -> Result<(), Box<dyn std::error::Error>> {
    let (dir, _, _) = fixture()?;
    let path = dir.path().join("in.forwarding.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
    record["pass_receipts"][0]["frame_serial"] = json!(0);
    fs::write(path, record.to_string())?;
    assert!(run(dir.path()).is_err());
    Ok(())
}

#[test]
fn rejects_invalid_utf8_selection_boundaries_and_boolean_offsets()
-> Result<(), Box<dyn std::error::Error>> {
    for anchor in [json!(1), json!(4), json!(true)] {
        let (dir, _, _) = fixture()?;
        let path = dir.path().join("in.forwarding.json");
        let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
        record["host"]["before"] = json!({
            "kind": "text", "path": "document.md", "text": "語",
            "selection_anchor": anchor, "selection_focus": 3,
            "document_revision": 1, "read_only": false, "dirty": false,
            "undo_len": 0, "redo_len": 0, "search": null,
            "binding_epoch": 1, "active_index": 0
        });
        fs::write(path, record.to_string())?;
        assert!(run(dir.path()).is_err());
    }
    Ok(())
}

#[test]
fn empty_png_is_rejected_even_when_both_hashes_match() -> Result<(), Box<dyn std::error::Error>> {
    let (dir, _, _) = fixture()?;
    fs::write(dir.path().join("in.png"), b"")?;
    let hash = sha256_raw_hex(b"");
    for name in ["in.manifest.json", "in.forwarding.json"] {
        let path = dir.path().join(name);
        let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
        record["png_sha256"] = json!(&hash);
        fs::write(path, record.to_string())?;
    }
    assert!(run(dir.path()).is_err());
    Ok(())
}

#[test]
fn cli_requires_artifact_dir_and_rejects_unknown_options() {
    use crate::source_closure::operational_lifecycle::run_cli;
    let missing = vec!["validate-functional-frames".to_owned()];
    assert!(
        matches!(run_cli(&missing), Err(error) if error.contains("missing required option --artifact-dir"))
    );
    let unknown = [
        "validate-functional-frames",
        "--artifact-dir",
        "ignored",
        "--run-id",
        "not-allowed",
    ]
    .map(str::to_owned);
    assert!(
        matches!(run_cli(&unknown), Err(error) if error.contains("unknown source-closure option: --run-id"))
    );
}

#[test]
fn checks_receipt_hashes_and_opaque_fingerprints() -> Result<(), Box<dyn std::error::Error>> {
    let (dir, _, _) = fixture()?;
    let path = dir.path().join("in.forwarding.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
    record["pass_receipts"][0]["paint_plan_hash"] = json!("not-a-sha256");
    fs::write(&path, record.to_string())?;
    assert!(run(dir.path()).is_err());
    let (dir, _, _) = fixture()?;
    let path = dir.path().join("in.forwarding.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
    record["pass_receipts"][0]["correlation_fingerprint"] = json!("vendor:opaque");
    fs::write(&path, record.to_string())?;
    run(dir.path())?;
    Ok(())
}

#[test]
fn allows_equal_but_rejects_decreasing_state_revision() -> Result<(), Box<dyn std::error::Error>> {
    let (dir, _, _) = fixture()?;
    let path = dir.path().join("out.forwarding.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
    record["pass_receipts"][0]["state_revision"] = json!(1);
    fs::write(&path, record.to_string())?;
    run(dir.path())?;
    let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
    record["pass_receipts"][0]["state_revision"] = json!(0);
    fs::write(path, record.to_string())?;
    assert!(run(dir.path()).is_err());
    Ok(())
}
