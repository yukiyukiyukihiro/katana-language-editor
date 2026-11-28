use super::support::{HASH_LENGTH, HEIGHT, WIDTH, encode_pixels, forwarding, run};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::fingerprint::{sha256_hex, sha256_raw_hex};
use serde_json::{Value, json};
use std::{fs, path::Path};

type TestResult = Result<(), Box<dyn std::error::Error>>;
const TRANSFER: &str = "kle.functional-tab-reorder-index.v1";
const UNGROUP: &str = "kle.functional-tab-ungroup-index.v1";

#[test]
fn reorder_schemas_require_their_own_stage_paths() -> TestResult {
    for (stage, schema, swapped, other_stage) in [
        ("ungroup", UNGROUP, TRANSFER, "transfer"),
        ("transfer", TRANSFER, UNGROUP, "ungroup"),
    ] {
        let dir = FixtureBuilder::root()?;
        write_frames(dir.path(), stage)?;
        write_workspace(dir.path(), stage == "transfer")?;
        write_index(dir.path(), schema)?;
        run(dir.path())?;
        write_index(dir.path(), swapped)?;
        assert!(
            matches!(run(dir.path()), Err(error) if error.contains("manifest path is missing"))
        );
        write_index(dir.path(), schema)?;
        let path = dir.path().join(format!("{stage}-applied.manifest.json"));
        let mut manifest: Value = serde_json::from_slice(&fs::read(&path)?)?;
        manifest["png_path"] = json!(format!("{other_stage}-applied.png"));
        fs::write(path, manifest.to_string())?;
        assert!(matches!(run(dir.path()), Err(error) if error.contains("frame manifest mismatch")));
    }
    Ok(())
}

#[test]
fn ungroup_requires_consecutive_effect_stamps_and_one_successful_write() -> TestResult {
    let dir = FixtureBuilder::root()?;
    write_frames(dir.path(), "ungroup")?;
    write_workspace(dir.path(), false)?;
    write_index(dir.path(), UNGROUP)?;
    let path = dir.path().join("workspace-reorder-effect.json");
    let original: Value = serde_json::from_slice(&fs::read(&path)?)?;
    for (key, value) in [
        ("successful_session_writes", json!(2)),
        ("applied", json!({"frame_number":8,"frame_serial":2})),
        ("applied", json!({"frame_number":2,"frame_serial":1})),
    ] {
        let mut effect = original.clone();
        effect[key] = value;
        fs::write(&path, effect.to_string())?;
        assert!(
            matches!(run(dir.path()), Err(error) if error.contains("tab reorder effect does not match"))
        );
    }
    Ok(())
}

#[test]
fn reorder_rejects_swapped_membership_effect_even_with_expected_stage_paths() -> TestResult {
    for (stage, schema, transfer, expected) in [
        ("ungroup", UNGROUP, true, "single same-position ungroup"),
        ("transfer", TRANSFER, false, "same-position group transfer"),
    ] {
        let dir = FixtureBuilder::root()?;
        write_frames(dir.path(), stage)?;
        write_workspace(dir.path(), transfer)?;
        write_index(dir.path(), schema)?;
        assert!(matches!(run(dir.path()), Err(error) if error.contains(expected)));
    }
    Ok(())
}

#[test]
fn ungroup_rejects_removing_the_other_tab_with_a_rebound_effect() -> TestResult {
    let dir = FixtureBuilder::root()?;
    let root = dir.path();
    write_frames(root, "ungroup")?;
    write_workspace(root, false)?;
    write_index(root, UNGROUP)?;
    let before: Value = serde_json::from_slice(&fs::read(root.join("workspace-before.json"))?)?;
    let mut after = before.clone();
    after["groups"] = json!([before["groups"][0]]);
    let after = after.to_string();
    fs::write(root.join("workspace-after.json"), &after)?;
    let effect = root.join("workspace-reorder-effect.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&effect)?)?;
    record["workspace_after_sha256"] = json!(sha256_hex(after.as_bytes()));
    fs::write(effect, record.to_string())?;
    assert!(matches!(run(root), Err(error) if error.contains("single same-position ungroup")));
    Ok(())
}

fn write_index(root: &Path, schema: &str) -> TestResult {
    fs::write(
        root.join("functional-stage-index.json"),
        json!({"schema":schema, "input_origin":"synthetic_raw_input",
            "dimensions":[WIDTH, HEIGHT]})
        .to_string(),
    )?;
    Ok(())
}

fn write_frames(root: &Path, stage: &str) -> TestResult {
    for (id, frame, shade) in [
        ("drag-input".into(), 1, 0),
        (format!("{stage}-applied"), 2, 40),
        (format!("{stage}-settled"), 3, 40),
    ] {
        let rgba = vec![shade; usize::try_from(WIDTH * HEIGHT * 4)?];
        let png = encode_pixels(WIDTH, HEIGHT, &rgba)?;
        let png_hash = sha256_raw_hex(&png);
        let pixel_hash = sha256_raw_hex(&rgba);
        let accessibility = format!("{:0>width$}", shade, width = HASH_LENGTH);
        let mut record = forwarding(&id, &png_hash, frame);
        let host = json!({"kind":"text", "path":"active.md", "text":"x",
            "selection_anchor":0, "selection_focus":0, "document_revision":1,
            "read_only":false, "dirty":false, "undo_len":0, "redo_len":0,
            "search":null, "binding_epoch":1, "active_index":0});
        record["host"] = json!({"before":host,"after":host});
        record["pixel_hash"] = json!(pixel_hash);
        record["accessibility_snapshot_hash"] = json!(accessibility);
        record["pass_receipts"][0]["accessibility_snapshot_hash"] = json!(accessibility);
        let manifest = json!({"width":WIDTH, "height":HEIGHT,
            "root_record_hash":"1".repeat(HASH_LENGTH), "pixel_hash":pixel_hash,
            "png_sha256":png_hash, "png_path":format!("{id}.png")});
        fs::write(root.join(format!("{id}.png")), png)?;
        fs::write(
            root.join(format!("{id}.manifest.json")),
            manifest.to_string(),
        )?;
        fs::write(
            root.join(format!("{id}.forwarding.json")),
            record.to_string(),
        )?;
    }
    Ok(())
}

fn write_workspace(root: &Path, transfer: bool) -> TestResult {
    let group = |id: &str, members: &[&str]| -> Value {
        json!({"id":id, "name":id, "color_hex":"#123456", "collapsed":false, "members":members})
    };
    let before = json!({"version":2, "tabs":[{"path":"active.md","pinned":false},
        {"path":"other.md","pinned":false}], "active_path":"active.md",
        "expanded_directories":[], "groups":[group("source", &["active.md"]),
            group("destination", &["other.md"])]});
    let mut after = before.clone();
    let members = if transfer {
        &["other.md", "active.md"][..]
    } else {
        &["other.md"][..]
    };
    after["groups"] = json!([group("destination", members)]);
    let before = before.to_string();
    let after = after.to_string();
    fs::write(root.join("workspace-before.json"), &before)?;
    fs::write(root.join("workspace-after.json"), &after)?;
    fs::write(
        root.join("workspace-reorder-effect.json"),
        json!({"schema":"kle.tab-reorder-effect-diagnostic.v1",
            "operation":"same_position_processed", "started_frame":0,
            "queued":{"frame_number":1,"frame_serial":1},
            "applied":{"frame_number":2,"frame_serial":2},
            "settled":{"frame_number":3,"frame_serial":3},
            "binding_epoch":1, "successful_session_writes":1,
            "workspace_before_sha256":sha256_hex(before.as_bytes()),
            "workspace_after_sha256":sha256_hex(after.as_bytes())})
        .to_string(),
    )?;
    Ok(())
}
