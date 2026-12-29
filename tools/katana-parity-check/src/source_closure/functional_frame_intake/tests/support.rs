use super::super::model::{FORWARDING, INDEX};
use super::super::{CliOptions, validate};
use crate::capability_manifest::capability_manifest_test_fixtures::{
    FixtureBuilder, FixtureDirectory,
};
use crate::source_closure::fingerprint::{sha256_hex, sha256_raw_hex};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub(super) const HASH_LENGTH: usize = 64;
pub(super) const WIDTH: u32 = 2;
pub(super) const HEIGHT: u32 = 3;
const PIXEL_HASH: &str = "44a5f7891570e5631e8c91c85186e6633f4ab5364f644040b2a00126a07985b6";
type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

#[path = "support/artifacts.rs"]
mod artifacts;
#[path = "clear_active.rs"]
mod clear_active;
pub(super) use artifacts::{
    encode_pixels, encoded_png, encoded_rgb8_png, forwarding, replace_png, write_frame,
};
pub(super) use clear_active::clear_active_fixture;

pub(super) fn fixture() -> TestResult<(FixtureDirectory, Value, Vec<u8>)> {
    let dir = FixtureBuilder::root()?;
    let png = encoded_png(WIDTH, HEIGHT, false)?;
    let hash = sha256_raw_hex(&png);
    let index = json!({"schema": INDEX, "input_origin": "synthetic_raw_input", "stage_pairs": [{"semantic_stage": "sample", "input_stage": "in", "settled_stage": "out", "dimensions": [WIDTH, HEIGHT]}]});
    write_frame(dir.path(), "in", &png, &hash, 1)?;
    write_frame(dir.path(), "out", &png, &hash, 2)?;
    fs::write(
        dir.path().join("functional-stage-index.json"),
        index.to_string(),
    )?;
    Ok((dir, index, png))
}

pub(super) fn expansion_fixture() -> TestResult<FixtureDirectory> {
    let (dir, _, png) = fixture()?;
    let png_hash = sha256_raw_hex(&png);
    let index = json!({"schema": "kle.functional-deferred-tab-index.v3", "input_origin": "synthetic_raw_input", "workspace_group_key": "group-key", "input_stage": "queued", "applied_stage": "applied", "settled_stage": "settled", "dimensions": [WIDTH, HEIGHT]});
    fs::write(
        dir.path().join("functional-stage-index.json"),
        index.to_string(),
    )?;
    for (id, revision) in [("queued", 1), ("applied", 2), ("settled", 3)] {
        let text = json!({"kind":"text", "path":"active.md", "text":"x", "selection_anchor":0, "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false, "undo_len":0, "redo_len":0, "search":null, "binding_epoch":1, "active_index":0});
        let mut record = forwarding(id, &png_hash, revision);
        record["host"] = json!({"before": text, "after": text});
        fs::write(
            dir.path().join(format!("{id}.forwarding.json")),
            record.to_string(),
        )?;
        fs::write(dir.path().join(format!("{id}.png")), &png)?;
        fs::write(dir.path().join(format!("{id}.manifest.json")), json!({"width":WIDTH,"height":HEIGHT,"root_record_hash":"1".repeat(HASH_LENGTH),"pixel_hash":PIXEL_HASH,"png_sha256":png_hash,"png_path":format!("/old/location/{id}.png")}).to_string())?;
    }
    let before = artifacts::workspace(true);
    let after = artifacts::workspace(false);
    fs::write(dir.path().join("workspace-before.json"), &before)?;
    fs::write(dir.path().join("workspace-after.json"), &after)?;
    fs::write(dir.path().join("workspace-effect.json"), json!({"schema":"kle.deferred-tab-effect-diagnostic.v2","workspace_group_key":"group-key","queued":{"frame_number":1,"frame_serial":1},"applied":{"frame_number":2,"frame_serial":2},"settled":{"frame_number":3,"frame_serial":3},"binding_epoch":1,"successful_session_writes":1,"workspace_before_sha256":sha256_hex(before.as_bytes()),"workspace_after_sha256":sha256_hex(after.as_bytes())}).to_string())?;
    Ok(dir)
}

pub(super) fn refresh_effect_workspace_hashes(root: &Path) -> TestResult<()> {
    let before = fs::read(root.join("workspace-before.json"))?;
    let after = fs::read(root.join("workspace-after.json"))?;
    let effect_path = root.join("workspace-effect.json");
    let mut effect: Value = serde_json::from_slice(&fs::read(&effect_path)?)?;
    effect["workspace_before_sha256"] = json!(sha256_hex(&before));
    effect["workspace_after_sha256"] = json!(sha256_hex(&after));
    fs::write(effect_path, effect.to_string())?;
    Ok(())
}

pub(super) fn run(root: &Path) -> Result<(), String> {
    validate(&CliOptions {
        values: [("artifact-dir".to_owned(), vec![root.display().to_string()])].into(),
    })
}

pub(super) fn mutate_index(index: &mut Value, change: &str) {
    match change {
        "duplicate" => index["stage_pairs"][0]["settled_stage"] = json!("in"),
        "label" => {
            let pair = index["stage_pairs"][0].clone();
            index["stage_pairs"] = json!([pair, pair]);
        }
        "unsafe" => index["stage_pairs"][0]["input_stage"] = json!("bad/name"),
        "missing" => index["stage_pairs"][0]["settled_stage"] = json!("absent"),
        "schema" => index["schema"] = json!("unknown"),
        "origin" => index["input_origin"] = json!("os_native"),
        "empty" => index["stage_pairs"] = json!([]),
        "zero_dimensions" => index["stage_pairs"][0]["dimensions"] = json!([0, 3]),
        "dimensions_mismatch" => index["stage_pairs"][0]["dimensions"] = json!([4, 3]),
        _ => index["unexpected"] = json!(true),
    }
}
