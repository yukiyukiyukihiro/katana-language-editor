use serde_json::{Value, json};
use std::fs;
#[path = "tests/deferred_clear_active.rs"]
mod deferred_clear_active;
#[path = "tests/deferred_preserve_outside_active.rs"]
mod deferred_preserve_outside_active;
#[path = "tests/position_reorder.rs"]
mod position_reorder;
#[path = "tests/reorder.rs"]
mod reorder;
#[path = "tests/support.rs"]
mod support;
use support::{HASH_LENGTH, fixture, mutate_index, run};

#[test]
fn accepts_structural_synthetic_records_only() -> Result<(), Box<dyn std::error::Error>> {
    let (dir, _, _) = fixture()?;
    run(dir.path())?;
    Ok(())
}

#[test]
fn rejects_corrupt_png_manifest_and_forwarding() -> Result<(), Box<dyn std::error::Error>> {
    let (dir, _, _) = fixture()?;
    fs::write(dir.path().join("in.png"), b"corrupt")?;
    assert!(run(dir.path()).is_err());
    let (dir, _, _) = fixture()?;
    let path = dir.path().join("in.manifest.json");
    let mut manifest: Value = serde_json::from_slice(&fs::read(&path)?)?;
    manifest["pixel_hash"] = json!("f".repeat(HASH_LENGTH));
    fs::write(path, manifest.to_string())?;
    assert!(run(dir.path()).is_err());
    let (dir, _, _) = fixture()?;
    let path = dir.path().join("in.forwarding.json");
    let mut forwarding: Value = serde_json::from_slice(&fs::read(&path)?)?;
    forwarding["png_sha256"] = json!("f".repeat(HASH_LENGTH));
    fs::write(path, forwarding.to_string())?;
    assert!(run(dir.path()).is_err());
    Ok(())
}

#[test]
fn rejects_unknown_frame_schemas_and_fields() -> Result<(), Box<dyn std::error::Error>> {
    for mutation in [
        "manifest_field",
        "forwarding_schema",
        "forwarding_field",
        "receipt_field",
        "host_field",
    ] {
        let (dir, _, _) = fixture()?;
        let path = match mutation {
            "manifest_field" => dir.path().join("in.manifest.json"),
            _ => dir.path().join("in.forwarding.json"),
        };
        let mut value: Value = serde_json::from_slice(&fs::read(&path)?)?;
        match mutation {
            "manifest_field" => value["extra"] = json!(true),
            "forwarding_schema" => value["schema"] = json!("unknown"),
            "receipt_field" => value["pass_receipts"][0]["extra"] = json!(true),
            "host_field" => value["host"]["before"]["extra"] = json!(true),
            _ => value["extra"] = json!(true),
        }
        fs::write(path, value.to_string())?;
        assert!(run(dir.path()).is_err(), "accepted mutation {mutation}");
    }
    Ok(())
}

#[test]
fn rejects_duplicate_unsafe_missing_and_unknown_index_data()
-> Result<(), Box<dyn std::error::Error>> {
    for change in [
        "duplicate",
        "label",
        "unsafe",
        "missing",
        "schema",
        "origin",
        "field",
        "empty",
        "zero_dimensions",
        "dimensions_mismatch",
    ] {
        let (dir, mut index, _) = fixture()?;
        mutate_index(&mut index, change);
        fs::write(
            dir.path().join("functional-stage-index.json"),
            index.to_string(),
        )?;
        assert!(run(dir.path()).is_err(), "accepted mutation {change}");
    }
    Ok(())
}

#[test]
fn rejects_root_order_host_and_settled_event_mismatches() -> Result<(), Box<dyn std::error::Error>>
{
    for change in ["root", "reverse", "host", "events"] {
        let (dir, _, _) = fixture()?;
        let path = dir.path().join("out.forwarding.json");
        let mut forwarding: Value = serde_json::from_slice(&fs::read(&path)?)?;
        match change {
            "root" => forwarding["pass_receipts"][0]["root_identity"] = json!("other"),
            "reverse" => forwarding["pass_receipts"][0]["frame_serial"] = json!(0),
            "host" => {
                forwarding["host"]["before"] =
                    json!({"kind":"unloaded", "path":"x", "binding_epoch":0, "active_index":0})
            }
            _ => forwarding["pass_receipts"][0]["event_cardinality"] = json!(1),
        }
        fs::write(path, forwarding.to_string())?;
        assert!(run(dir.path()).is_err(), "accepted mutation {change}");
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_frame_files() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::symlink;
    for name in [
        "functional-stage-index.json",
        "in.png",
        "in.manifest.json",
        "in.forwarding.json",
    ] {
        let (dir, _, _) = fixture()?;
        let original = dir.path().join(name);
        let target = dir.path().join("link-target");
        fs::rename(&original, &target)?;
        symlink(target, original)?;
        assert!(run(dir.path()).is_err(), "accepted symlink {name}");
    }
    Ok(())
}

#[path = "tests/metadata.rs"]
mod metadata;
#[path = "tests/nontext.rs"]
mod nontext;
#[path = "tests/search_state.rs"]
mod search_state;

#[path = "tests/deferred_expansion.rs"]
mod deferred_expansion;
#[path = "tests/png.rs"]
mod png;
