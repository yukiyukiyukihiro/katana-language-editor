use super::*;

pub(in super::super) fn clear_active_fixture() -> TestResult<FixtureDirectory> {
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
        let accessibility_hash = "3".repeat(HASH_LENGTH - 1) + &(accessibility + 1).to_string();
        frame["png_sha256"] = json!(png_hash);
        frame["pixel_hash"] = json!(pixel_hash);
        frame["accessibility_snapshot_hash"] = json!(accessibility_hash.clone());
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
