use super::support::{clear_active_fixture, refresh_effect_workspace_hashes, run};
use crate::source_closure::fingerprint::sha256_raw_hex;
use serde_json::{Value, json};
use std::{fs, path::Path};

fn mutate(path: &Path, update: impl FnOnce(&mut Value)) -> Result<(), Box<dyn std::error::Error>> {
    let mut value: Value = serde_json::from_slice(&fs::read(path)?)?;
    update(&mut value);
    fs::write(path, value.to_string())?;
    Ok(())
}

#[test]
fn accepts_all_member_collapse_clearing_active() -> Result<(), Box<dyn std::error::Error>> {
    let dir = clear_active_fixture()?;
    run(dir.path())?;
    Ok(())
}

#[test]
fn accepts_unopened_group_member_when_clearing_active() -> Result<(), Box<dyn std::error::Error>> {
    let dir = clear_active_fixture()?;
    for file in ["workspace-before.json", "workspace-after.json"] {
        mutate(&dir.path().join(file), |snapshot| {
            snapshot["groups"][0]["members"] = json!(["active.md", "unopened.md"]);
        })?;
    }
    refresh_effect_workspace_hashes(dir.path())?;
    run(dir.path())?;
    Ok(())
}

#[test]
fn rejects_input_pixels_reused_by_applied_and_settled_frames()
-> Result<(), Box<dyn std::error::Error>> {
    for stage in ["applied", "settled"] {
        let dir = clear_active_fixture()?;
        let root = dir.path();
        let input_png = fs::read(root.join("queued.png"))?;
        let png_hash = sha256_raw_hex(&input_png);
        fs::write(root.join(format!("{stage}.png")), input_png)?;
        for (name, fields) in [
            (
                format!("{stage}.manifest.json"),
                ["png_sha256", "pixel_hash"],
            ),
            (
                format!("{stage}.forwarding.json"),
                ["png_sha256", "pixel_hash"],
            ),
        ] {
            let path = root.join(name);
            let mut value: Value = serde_json::from_slice(&fs::read(&path)?)?;
            let input_manifest: Value =
                serde_json::from_slice(&fs::read(root.join("queued.manifest.json"))?)?;
            value[fields[0]] = json!(png_hash);
            value[fields[1]] = input_manifest["pixel_hash"].clone();
            fs::write(path, value.to_string())?;
        }
        assert_eq!(
            run(root),
            Err("deferred tab clear-active frames do not show a visible and accessibility transition".into()),
            "accepted input pixels reused by {stage} frame"
        );
    }
    Ok(())
}

#[test]
fn rejects_input_accessibility_hash_reused_by_applied_and_settled_frames()
-> Result<(), Box<dyn std::error::Error>> {
    for stage in ["applied", "settled"] {
        let dir = clear_active_fixture()?;
        let root = dir.path();
        let input: Value = serde_json::from_slice(&fs::read(root.join("queued.forwarding.json"))?)?;
        let hash = input["accessibility_snapshot_hash"].clone();
        let path = root.join(format!("{stage}.forwarding.json"));
        let mut frame: Value = serde_json::from_slice(&fs::read(&path)?)?;
        frame["accessibility_snapshot_hash"] = hash.clone();
        frame["pass_receipts"][0]["accessibility_snapshot_hash"] = hash;
        fs::write(path, frame.to_string())?;
        assert_eq!(
            run(root),
            Err("deferred tab clear-active frames do not show a visible and accessibility transition".into()),
            "accepted input accessibility hash reused by {stage} frame"
        );
    }
    Ok(())
}

#[test]
fn rejects_outside_member_retained_active_missing_or_empty_saved_path_and_epoch_mismatch()
-> Result<(), Box<dyn std::error::Error>> {
    for mutation in [
        "outside",
        "retained",
        "missing",
        "empty",
        "epoch",
        "downgrade",
        "dormant_member",
    ] {
        let dir = clear_active_fixture()?;
        match mutation {
            "outside" => {
                for file in ["workspace-before.json", "workspace-after.json"] {
                    mutate(&dir.path().join(file), |v| {
                        v["tabs"] = json!([
                            {"path":"active.md","pinned":false},
                            {"path":"outside.md","pinned":false}
                        ]);
                    })?;
                }
            }
            "retained" => mutate(&dir.path().join("applied.forwarding.json"), |v| {
                v["host"]["after"] = v["host"]["before"].clone()
            })?,
            "missing" => mutate(&dir.path().join("workspace-after.json"), |v| {
                if let Some(snapshot) = v.as_object_mut() {
                    snapshot.remove("active_path");
                }
            })?,
            "empty" => mutate(&dir.path().join("workspace-after.json"), |v| {
                v["active_path"] = json!("")
            })?,
            "downgrade" => mutate(&dir.path().join("functional-stage-index.json"), |v| {
                v["schema"] = json!("kle.functional-deferred-tab-index.v3")
            })?,
            "dormant_member" => {
                for file in ["workspace-before.json", "workspace-after.json"] {
                    mutate(&dir.path().join(file), |v| {
                        v["tabs"] = json!([{"path":"other.md","pinned":false}]);
                        v["groups"][0]["members"] = json!(["active.md", "other.md"]);
                    })?;
                }
            }
            _ => mutate(&dir.path().join("workspace-effect.json"), |v| {
                v["binding_epoch"] = json!(8)
            })?,
        }
        let result = run(dir.path());
        if matches!(mutation, "outside" | "dormant_member") {
            assert_eq!(
                result,
                Err(
                    "deferred tab workspace does not contain exclusively the active group members"
                        .into()
                )
            );
        } else {
            assert!(result.is_err(), "accepted v4 mutation {mutation}");
        }
    }
    Ok(())
}
