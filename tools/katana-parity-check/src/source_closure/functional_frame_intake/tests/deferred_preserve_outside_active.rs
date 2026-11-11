use super::support::{clear_active_fixture, refresh_effect_workspace_hashes, run};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn mutate(path: &Path, update: impl FnOnce(&mut Value)) -> Result<(), Box<dyn std::error::Error>> {
    let mut value: Value = serde_json::from_slice(&fs::read(path)?)?;
    update(&mut value);
    fs::write(path, value.to_string())?;
    Ok(())
}

fn preserve_outside_fixture() -> Result<
    crate::capability_manifest::capability_manifest_test_fixtures::FixtureDirectory,
    Box<dyn std::error::Error>,
> {
    let dir = clear_active_fixture()?;
    let root = dir.path();
    mutate(&root.join("functional-stage-index.json"), |v| {
        v["schema"] = json!("kle.functional-deferred-tab-index.v5")
    })?;
    let active = json!({"kind":"text","path":"outside.md","text":"x","selection_anchor":0,"selection_focus":0,"document_revision":1,"read_only":false,"dirty":false,"undo_len":0,"redo_len":0,"search":null,"binding_epoch":7,"active_index":1});
    for id in ["queued", "applied", "settled"] {
        mutate(&root.join(format!("{id}.forwarding.json")), |v| {
            v["host"] = json!({"before":active,"after":active});
        })?;
    }
    let before = json!({"version":2,"tabs":[{"path":"member.md","pinned":false},{"path":"outside.md","pinned":false}],"active_path":"outside.md","expanded_directories":["docs"],"groups":[{"id":"group-key","name":"group","color_hex":"#123456","collapsed":false,"members":["member.md"]}]}).to_string();
    let after = json!({"version":2,"tabs":[{"path":"member.md","pinned":false},{"path":"outside.md","pinned":false}],"active_path":"outside.md","expanded_directories":["docs"],"groups":[{"id":"group-key","name":"group","color_hex":"#123456","collapsed":true,"members":["member.md"]}]}).to_string();
    fs::write(root.join("workspace-before.json"), &before)?;
    fs::write(root.join("workspace-after.json"), &after)?;
    mutate(&root.join("workspace-effect.json"), |v| {
        v["binding_epoch"] = json!(7);
    })?;
    refresh_effect_workspace_hashes(root)?;
    Ok(dir)
}

#[test]
fn accepts_collapse_preserving_active_document_outside_group()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = preserve_outside_fixture()?;
    run(dir.path())?;
    Ok(())
}

#[test]
fn rejects_changed_active_binding_or_non_collapse_workspace()
-> Result<(), Box<dyn std::error::Error>> {
    for mutation in [
        "active",
        "binding",
        "expanded",
        "active_path",
        "other_group",
    ] {
        let dir = preserve_outside_fixture()?;
        let root = dir.path();
        match mutation {
            "active" => mutate(&root.join("applied.forwarding.json"), |v| {
                v["host"]["after"]["path"] = json!("member.md");
            })?,
            "binding" => mutate(&root.join("settled.forwarding.json"), |v| {
                v["host"]["after"]["binding_epoch"] = json!(8);
            })?,
            "expanded" => mutate(&root.join("workspace-after.json"), |v| {
                v["groups"][0]["collapsed"] = json!(false);
            })?,
            "active_path" => mutate(&root.join("workspace-after.json"), |v| {
                v["active_path"] = json!("member.md");
            })?,
            _ => mutate(&root.join("workspace-after.json"), |v| {
                v["groups"][0]["name"] = json!("changed");
            })?,
        }
        refresh_effect_workspace_hashes(root)?;
        assert!(run(root).is_err(), "accepted v5 mutation {mutation}");
    }
    Ok(())
}

#[test]
fn rejects_missing_visible_or_accessibility_transition() -> Result<(), Box<dyn std::error::Error>> {
    for field in ["pixel_hash", "accessibility_snapshot_hash"] {
        let dir = preserve_outside_fixture()?;
        let root = dir.path();
        let queued: Value =
            serde_json::from_slice(&fs::read(root.join("queued.forwarding.json"))?)?;
        mutate(&root.join("applied.forwarding.json"), |v| {
            v[field] = queued[field].clone();
            if field == "accessibility_snapshot_hash" {
                v["pass_receipts"][0][field] = queued[field].clone();
            }
        })?;
        assert!(run(root).is_err(), "accepted unchanged {field}");
    }
    Ok(())
}
