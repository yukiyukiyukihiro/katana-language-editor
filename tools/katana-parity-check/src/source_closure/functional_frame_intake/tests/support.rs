use super::super::model::{FORWARDING, INDEX};
use super::super::{CliOptions, validate};
use crate::capability_manifest::capability_manifest_test_fixtures::{
    FixtureBuilder, FixtureDirectory,
};
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::fingerprint::sha256_raw_hex;
use png::{BitDepth, ColorType, Encoder};
use serde_json::{Value, json};
use std::{fs, path::Path};

pub(super) const HASH_LENGTH: usize = 64;
pub(super) const WIDTH: u32 = 2;
pub(super) const HEIGHT: u32 = 3;
const PIXEL_HASH: &str = "44a5f7891570e5631e8c91c85186e6633f4ab5364f644040b2a00126a07985b6";
type TestResult<T> = Result<T, Box<dyn std::error::Error>>;

pub(super) fn fixture() -> TestResult<(FixtureDirectory, Value, Vec<u8>)> {
    let dir = FixtureBuilder::root()?;
    let png = encoded_png(WIDTH, HEIGHT, false)?;
    let hash = sha256_raw_hex(&png);
    let index = json!({
        "schema": INDEX, "input_origin": "synthetic_raw_input",
        "stage_pairs": [{"semantic_stage": "sample", "input_stage": "in",
            "settled_stage": "out", "dimensions": [WIDTH, HEIGHT]}]
    });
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
    let index = json!({
        "schema": "kle.functional-deferred-tab-index.v3",
        "input_origin": "synthetic_raw_input",
        "workspace_group_key": "group-key",
        "input_stage": "queued",
        "applied_stage": "applied",
        "settled_stage": "settled",
        "dimensions": [WIDTH, HEIGHT]
    });
    fs::write(
        dir.path().join("functional-stage-index.json"),
        index.to_string(),
    )?;
    for (id, revision, before, after) in [
        (
            "queued",
            1,
            json!({"kind":"text", "path":"active.md", "text":"x", "selection_anchor":0, "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false, "undo_len":0, "redo_len":0, "search":null, "binding_epoch":1, "active_index":0}),
            json!({"kind":"text", "path":"active.md", "text":"x", "selection_anchor":0, "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false, "undo_len":0, "redo_len":0, "search":null, "binding_epoch":1, "active_index":0}),
        ),
        (
            "applied",
            2,
            json!({"kind":"text", "path":"active.md", "text":"x", "selection_anchor":0, "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false, "undo_len":0, "redo_len":0, "search":null, "binding_epoch":1, "active_index":0}),
            json!({"kind":"text", "path":"active.md", "text":"x", "selection_anchor":0, "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false, "undo_len":0, "redo_len":0, "search":null, "binding_epoch":1, "active_index":0}),
        ),
        (
            "settled",
            3,
            json!({"kind":"text", "path":"active.md", "text":"x", "selection_anchor":0, "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false, "undo_len":0, "redo_len":0, "search":null, "binding_epoch":1, "active_index":0}),
            json!({"kind":"text", "path":"active.md", "text":"x", "selection_anchor":0, "selection_focus":0, "document_revision":1, "read_only":false, "dirty":false, "undo_len":0, "redo_len":0, "search":null, "binding_epoch":1, "active_index":0}),
        ),
    ] {
        let mut record = forwarding(id, &png_hash, revision);
        record["host"] = json!({"before": before, "after": after});
        let path = dir.path().join(format!("{id}.forwarding.json"));
        fs::write(path, record.to_string())?;
        fs::write(dir.path().join(format!("{id}.png")), &png)?;
        let manifest = json!({"width":WIDTH, "height":HEIGHT, "root_record_hash":"1".repeat(HASH_LENGTH), "pixel_hash":PIXEL_HASH, "png_sha256":png_hash, "png_path":format!("/old/location/{id}.png")});
        fs::write(
            dir.path().join(format!("{id}.manifest.json")),
            manifest.to_string(),
        )?;
    }
    let before = workspace(true);
    let after = workspace(false);
    fs::write(dir.path().join("workspace-before.json"), &before)?;
    fs::write(dir.path().join("workspace-after.json"), &after)?;
    fs::write(dir.path().join("workspace-effect.json"), json!({
        "schema":"kle.deferred-tab-effect-diagnostic.v2", "workspace_group_key":"group-key",
        "queued":{"frame_number":1,"frame_serial":1}, "applied":{"frame_number":2,"frame_serial":2},
        "settled":{"frame_number":3,"frame_serial":3}, "binding_epoch":1, "successful_session_writes":1,
        "workspace_before_sha256":sha256_hex(before.as_bytes()), "workspace_after_sha256":sha256_hex(after.as_bytes())
    }).to_string())?;
    Ok(dir)
}

pub(super) fn clear_active_fixture() -> TestResult<FixtureDirectory> {
    let dir = expansion_fixture()?;
    let index = json!({"schema":"kle.functional-deferred-tab-index.v4","input_origin":"synthetic_raw_input","workspace_group_key":"group-key","input_stage":"queued","applied_stage":"applied","settled_stage":"settled","dimensions":[WIDTH,HEIGHT]});
    fs::write(
        dir.path().join("functional-stage-index.json"),
        index.to_string(),
    )?;
    for (id, epoch, pixel, accessibility) in [
        ("queued", 1, 0, 0),
        ("applied", 2, 1, 1),
        ("settled", 3, 2, 2),
    ] {
        let rgba = vec![u8::try_from(pixel * 40)?; usize::try_from(WIDTH * HEIGHT * 4)?];
        let png = encode_pixels(WIDTH, HEIGHT, &rgba)?;
        let png_hash = sha256_raw_hex(&png);
        let pixel_hash = sha256_raw_hex(&rgba);
        fs::write(dir.path().join(format!("{id}.png")), &png)?;
        let manifest_path = dir.path().join(format!("{id}.manifest.json"));
        let mut manifest: Value = serde_json::from_slice(&fs::read(&manifest_path)?)?;
        manifest["png_sha256"] = json!(png_hash);
        manifest["pixel_hash"] = json!(pixel_hash);
        fs::write(manifest_path, manifest.to_string())?;
        let path = dir.path().join(format!("{id}.forwarding.json"));
        let mut frame: Value = serde_json::from_slice(&fs::read(&path)?)?;
        let text = json!({"kind":"text","path":"active.md","text":"x","selection_anchor":0,"selection_focus":0,"document_revision":1,"read_only":false,"dirty":false,"undo_len":0,"redo_len":0,"search":null,"binding_epoch":7,"active_index":0});
        let none = json!({"kind":"none","binding_epoch":7});
        frame["host"] = match id {
            "applied" => json!({"before":text,"after":none}),
            "settled" => json!({"before":none,"after":none}),
            _ => json!({"before":text,"after":text}),
        };
        frame["png_sha256"] = json!(png_hash);
        frame["pixel_hash"] = json!(pixel_hash);
        let accessibility_hash = "3".repeat(HASH_LENGTH - 1) + &(accessibility + 1).to_string();
        frame["accessibility_snapshot_hash"] = json!(accessibility_hash);
        frame["pass_receipts"][0]["accessibility_snapshot_hash"] = json!(accessibility_hash);
        frame["pass_receipts"][0]["frame_serial"] = json!(epoch);
        fs::write(path, frame.to_string())?;
    }
    let before = json!({"version":2,"tabs":[{"path":"active.md","pinned":false}],"active_path":"active.md","expanded_directories":["docs"],"groups":[{"id":"group-key","name":"group","color_hex":"#123456","collapsed":false,"members":["active.md"]}]}).to_string();
    let after = json!({"version":2,"tabs":[{"path":"active.md","pinned":false}],"active_path":null,"expanded_directories":["docs"],"groups":[{"id":"group-key","name":"group","color_hex":"#123456","collapsed":true,"members":["active.md"]}]}).to_string();
    fs::write(dir.path().join("workspace-before.json"), &before)?;
    fs::write(dir.path().join("workspace-after.json"), &after)?;
    let effect_path = dir.path().join("workspace-effect.json");
    let mut effect: Value = serde_json::from_slice(&fs::read(&effect_path)?)?;
    effect["binding_epoch"] = json!(7);
    effect["workspace_before_sha256"] = json!(sha256_hex(before.as_bytes()));
    effect["workspace_after_sha256"] = json!(sha256_hex(after.as_bytes()));
    fs::write(effect_path, effect.to_string())?;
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

fn workspace(collapsed: bool) -> String {
    json!({"version":2,"tabs":[{"path":"active.md","pinned":false},{"path":"second.md","pinned":false}],"active_path":"active.md","expanded_directories":["docs"],"groups":[{"id":"group-key","name":"group","color_hex":"#123456","collapsed":collapsed,"members":["second.md"]}]}).to_string()
}

fn write_frame(root: &Path, id: &str, png: &[u8], png_hash: &str, revision: u64) -> TestResult<()> {
    let manifest = json!({
        "width": WIDTH, "height": HEIGHT, "root_record_hash": "1".repeat(HASH_LENGTH),
        "pixel_hash": PIXEL_HASH, "png_sha256": png_hash,
        "png_path": format!("/old/location/{id}.png")
    });
    fs::write(root.join(format!("{id}.png")), png)?;
    fs::write(
        root.join(format!("{id}.manifest.json")),
        manifest.to_string(),
    )?;
    fs::write(
        root.join(format!("{id}.forwarding.json")),
        forwarding(id, png_hash, revision).to_string(),
    )?;
    Ok(())
}

pub(super) fn encoded_png(width: u32, height: u32, animated: bool) -> TestResult<Vec<u8>> {
    encode(width, height, animated, ColorType::Rgba)
}

pub(super) fn encoded_rgb8_png(width: u32, height: u32) -> TestResult<Vec<u8>> {
    encode(width, height, false, ColorType::Rgb)
}

pub(super) fn encode_pixels(width: u32, height: u32, rgba: &[u8]) -> TestResult<Vec<u8>> {
    let mut bytes = Vec::new();
    {
        let mut encoder = Encoder::new(&mut bytes, width, height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(BitDepth::Eight);
        encoder.write_header()?.write_image_data(rgba)?;
    }
    Ok(bytes)
}

fn encode(width: u32, height: u32, animated: bool, color: ColorType) -> TestResult<Vec<u8>> {
    let mut bytes = Vec::new();
    {
        let mut encoder = Encoder::new(&mut bytes, width, height);
        encoder.set_color(color);
        encoder.set_depth(BitDepth::Eight);
        if animated {
            encoder.set_animated(1, 0)?;
        }
        let mut writer = encoder.write_header()?;
        let size = usize::try_from(width)?
            .checked_mul(usize::try_from(height)?)
            .and_then(|pixels| pixels.checked_mul(color.samples()))
            .ok_or("PNG fixture size overflow")?;
        writer.write_image_data(&vec![u8::MAX; size])?;
        writer.write_chunk(::png::chunk::tEXt, b"fixture\0value")?;
        writer.finish()?;
    }
    Ok(bytes)
}

pub(super) fn replace_png(dir: &Path, id: &str, png: &[u8]) -> TestResult<()> {
    let hash = sha256_raw_hex(png);
    fs::write(dir.join(format!("{id}.png")), png)?;
    for name in [
        format!("{id}.manifest.json"),
        format!("{id}.forwarding.json"),
    ] {
        let path = dir.join(name);
        let mut value: Value = serde_json::from_slice(&fs::read(&path)?)?;
        value["png_sha256"] = json!(hash);
        fs::write(path, value.to_string())?;
    }
    Ok(())
}

pub(super) fn forwarding(id: &str, png_hash: &str, revision: u64) -> Value {
    json!({
        "schema": FORWARDING, "stage_id": id, "png_sha256": png_hash,
        "pixel_hash": PIXEL_HASH, "root_record_hash": "1".repeat(HASH_LENGTH),
        "accessibility_snapshot_hash": "3".repeat(HASH_LENGTH), "pass_receipts": [receipt(revision)],
        "host": {"before": {"kind": "none", "binding_epoch":0}, "after": {"kind": "none", "binding_epoch":0}}
    })
}

fn receipt(revision: u64) -> Value {
    json!({
        "root_identity": "root", "frame_serial": revision,
        "presentation_revision": revision, "state_revision": revision,
        "record_hash": "1".repeat(HASH_LENGTH), "paint_plan_hash": "4".repeat(HASH_LENGTH),
        "accessibility_snapshot_hash": "3".repeat(HASH_LENGTH),
        "correlation_fingerprint": "correlation", "event_batch_fingerprint": "events",
        "event_cardinality": 0, "consumed_once": true
    })
}

pub(super) fn run(root: &Path) -> Result<(), String> {
    let options = CliOptions {
        values: [("artifact-dir".to_owned(), vec![root.display().to_string()])].into(),
    };
    validate(&options)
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
