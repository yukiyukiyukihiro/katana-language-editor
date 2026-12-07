use super::support::{HEIGHT, WIDTH, encode_pixels, forwarding, run};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::fingerprint::{sha256_hex, sha256_raw_hex};
use serde_json::{Value, json};
use std::{fs, path::Path};

const POSITION: &str = "kle.functional-tab-position-reorder-index.v1";
const BEFORE_INDEX: usize = 3;
const AFTER_INDEX: usize = 1;

#[test]
fn position_reorder_accepts_one_active_tab_move() -> Result<(), Box<dyn std::error::Error>> {
    let dir = FixtureBuilder::root()?;
    write_frames(dir.path())?;
    write_workspace(dir.path(), false)?;
    write_index(dir.path())?;
    run(dir.path())?;
    Ok(())
}

#[test]
fn position_reorder_rejects_same_position_and_other_tab_tamper()
-> Result<(), Box<dyn std::error::Error>> {
    for tamper in [
        "same_position",
        "other_path",
        "other_pin",
        "duplicate_active",
        "cross_pinned",
        "interior_group",
        "wrong_index",
    ] {
        let dir = FixtureBuilder::root()?;
        write_frames(dir.path())?;
        write_workspace(dir.path(), tamper == "same_position")?;
        write_index(dir.path())?;
        if tamper != "same_position" {
            tamper_other_tab(dir.path(), tamper)?;
        }
        assert!(
            run(dir.path()).is_err(),
            "accepted position tamper {tamper}"
        );
    }
    Ok(())
}

fn write_index(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(
        root.join("functional-stage-index.json"),
        json!({
            "schema": POSITION, "input_origin": "synthetic_raw_input",
            "dimensions": [WIDTH, HEIGHT]
        })
        .to_string(),
    )?;
    Ok(())
}

fn write_frames(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    for (id, frame, shade) in [
        ("drag-input", 1, 0),
        ("reorder-applied", 2, 40),
        ("reorder-settled", 3, 40),
    ] {
        let rgba = vec![shade; usize::try_from(WIDTH * HEIGHT * 4)?];
        let png = encode_pixels(WIDTH, HEIGHT, &rgba)?;
        let png_hash = sha256_raw_hex(&png);
        let pixel_hash = sha256_raw_hex(&rgba);
        let accessibility = format!("{shade:0>64}");
        let mut record = forwarding(id, &png_hash, frame);
        record["host"] = hosts(id);
        record["pixel_hash"] = json!(pixel_hash);
        record["accessibility_snapshot_hash"] = json!(accessibility);
        record["pass_receipts"][0]["accessibility_snapshot_hash"] = json!(accessibility);
        fs::write(root.join(format!("{id}.png")), png)?;
        fs::write(
            root.join(format!("{id}.manifest.json")),
            json!({
                "width":WIDTH, "height":HEIGHT, "root_record_hash":"1".repeat(64),
                "pixel_hash":pixel_hash, "png_sha256":png_hash, "png_path":format!("{id}.png")
            })
            .to_string(),
        )?;
        fs::write(
            root.join(format!("{id}.forwarding.json")),
            record.to_string(),
        )?;
    }
    Ok(())
}

fn hosts(id: &str) -> Value {
    let (before, after) = match id {
        "drag-input" => (BEFORE_INDEX, BEFORE_INDEX),
        "reorder-applied" => (BEFORE_INDEX, AFTER_INDEX),
        _ => (AFTER_INDEX, AFTER_INDEX),
    };
    let host = |index| {
        json!({"kind":"text", "path":"active.md", "text":"x",
        "selection_anchor":0, "selection_focus":0, "document_revision":1,
        "read_only":false, "dirty":false, "undo_len":0, "redo_len":0,
        "search":null, "binding_epoch":1, "active_index":index})
    };
    json!({"before":host(before),"after":host(after)})
}

fn write_workspace(root: &Path, same_position: bool) -> Result<(), Box<dyn std::error::Error>> {
    let group = |id: &str, members: &[&str]| {
        json!({"id":id, "name":id,
        "color_hex":"#123456", "collapsed":false, "members":members})
    };
    let before = json!({"version":2, "tabs":[{"path":"pinned.md","pinned":true},
        {"path":"first.md","pinned":false}, {"path":"last.md","pinned":false},
        {"path":"active.md","pinned":false}],
        "active_path":"active.md", "expanded_directories":[], "groups":[
        group("active", &["active.md"]), group("other", &["first.md", "last.md"]) ]});
    let after = if same_position {
        before.clone()
    } else {
        json!({
            "version":2, "tabs":[{"path":"pinned.md","pinned":true},
            {"path":"active.md","pinned":false}, {"path":"first.md","pinned":false},
            {"path":"last.md","pinned":false}],
            "active_path":"active.md", "expanded_directories":[],
            "groups":[group("other", &["first.md", "last.md"])]
        })
    };
    write_snapshots(root, &before, &after, "move_processed")
}

fn write_snapshots(
    root: &Path,
    before: &Value,
    after: &Value,
    operation: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let before_text = before.to_string();
    let after_text = after.to_string();
    fs::write(root.join("workspace-before.json"), &before_text)?;
    fs::write(root.join("workspace-after.json"), &after_text)?;
    fs::write(root.join("workspace-reorder-effect.json"), json!({
        "schema":"kle.tab-reorder-effect-diagnostic.v1", "operation":operation,
        "started_frame":0, "queued":{"frame_number":1,"frame_serial":1},
        "applied":{"frame_number":2,"frame_serial":2},
        "settled":{"frame_number":3,"frame_serial":3}, "binding_epoch":1,
        "successful_session_writes":1, "workspace_before_sha256":sha256_hex(before_text.as_bytes()),
        "workspace_after_sha256":sha256_hex(after_text.as_bytes())
    }).to_string())?;
    Ok(())
}

fn tamper_other_tab(root: &Path, kind: &str) -> Result<(), Box<dyn std::error::Error>> {
    if kind == "wrong_index" {
        let path = root.join("reorder-applied.forwarding.json");
        let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
        record["host"]["after"]["active_index"] = json!(BEFORE_INDEX);
        fs::write(path, record.to_string())?;
        return Ok(());
    }
    let path = root.join("workspace-after.json");
    let mut after: Value = serde_json::from_slice(&fs::read(&path)?)?;
    if kind == "other_path" {
        after["tabs"][3]["path"] = json!("tampered.md");
    }
    if kind == "other_pin" {
        after["tabs"][3]["pinned"] = json!(true);
    }
    if kind == "duplicate_active" {
        after["tabs"][3]["path"] = json!("active.md");
    }
    if kind == "cross_pinned" {
        after["tabs"] = json!([
            {"path":"active.md", "pinned":false},
            {"path":"pinned.md", "pinned":true},
            {"path":"first.md", "pinned":false},
            {"path":"last.md", "pinned":false}
        ]);
    }
    if kind == "interior_group" {
        after["tabs"] = json!([
            {"path":"pinned.md", "pinned":true},
            {"path":"first.md", "pinned":false},
            {"path":"active.md", "pinned":false},
            {"path":"last.md", "pinned":false}
        ]);
    }
    let text = after.to_string();
    fs::write(&path, &text)?;
    let effect = root.join("workspace-reorder-effect.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&effect)?)?;
    record["workspace_after_sha256"] = json!(sha256_hex(text.as_bytes()));
    fs::write(effect, record.to_string())?;
    Ok(())
}
