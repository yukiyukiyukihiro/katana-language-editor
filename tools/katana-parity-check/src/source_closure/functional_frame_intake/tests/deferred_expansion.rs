use super::support::{expansion_fixture, run};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn mutate_json(
    path: &Path,
    update: impl FnOnce(&mut Value),
) -> Result<(), Box<dyn std::error::Error>> {
    let mut value: Value = serde_json::from_slice(&fs::read(path)?)?;
    update(&mut value);
    fs::write(path, value.to_string())?;
    Ok(())
}

#[test]
fn expansion_bundle_rejects_cross_root_receipt_replacement()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = expansion_fixture()?;
    run(dir.path())?;
    let path = dir.path().join("applied.forwarding.json");
    mutate_json(&path, |value| {
        value["pass_receipts"][0]["root_identity"] = json!("other-root")
    })?;
    assert_eq!(
        run(dir.path()),
        Err("functional frames crossed root identity".to_owned())
    );
    Ok(())
}

#[test]
fn expansion_bundle_rejects_effect_from_another_group_key() -> Result<(), Box<dyn std::error::Error>>
{
    let dir = expansion_fixture()?;
    run(dir.path())?;
    let path = dir.path().join("workspace-effect.json");
    mutate_json(&path, |value| {
        value["workspace_group_key"] = json!("another-run-group")
    })?;
    assert_eq!(
        run(dir.path()),
        Err("deferred tab effect diagnostic does not match workspace operation".to_owned())
    );
    Ok(())
}

#[test]
fn expansion_bundle_rejects_workspace_bytes_not_bound_by_effect_hash()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = expansion_fixture()?;
    run(dir.path())?;
    let path = dir.path().join("workspace-before.json");
    let mut bytes = fs::read(&path)?;
    bytes.push(b' ');
    fs::write(path, bytes)?;
    assert_eq!(
        run(dir.path()),
        Err("deferred tab effect diagnostic does not match workspace operation".to_owned())
    );
    Ok(())
}
