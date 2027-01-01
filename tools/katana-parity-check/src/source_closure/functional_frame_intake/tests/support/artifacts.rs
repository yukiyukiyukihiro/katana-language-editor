use super::*;
use png::{BitDepth, ColorType, Encoder};

pub(super) fn workspace(collapsed: bool) -> String {
    json!({"version":2,"tabs":[{"path":"active.md","pinned":false},{"path":"second.md","pinned":false}],"active_path":"active.md","expanded_directories":["docs"],"groups":[{"id":"group-key","name":"group","color_hex":"#123456","collapsed":collapsed,"members":["second.md"]}]}).to_string()
}

pub(in super::super) fn write_frame(
    root: &Path,
    id: &str,
    png: &[u8],
    png_hash: &str,
    revision: u64,
) -> TestResult<()> {
    let manifest = json!({"width":WIDTH,"height":HEIGHT,"root_record_hash":"1".repeat(HASH_LENGTH),"pixel_hash":PIXEL_HASH,"png_sha256":png_hash,"png_path":format!("/old/location/{id}.png")});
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

pub(in super::super) fn encoded_png(
    width: u32,
    height: u32,
    animated: bool,
) -> TestResult<Vec<u8>> {
    encode(width, height, animated, ColorType::Rgba)
}
pub(in super::super) fn encoded_rgb8_png(width: u32, height: u32) -> TestResult<Vec<u8>> {
    encode(width, height, false, ColorType::Rgb)
}
pub(in super::super) fn encode_pixels(width: u32, height: u32, rgba: &[u8]) -> TestResult<Vec<u8>> {
    let mut bytes = Vec::new();
    let mut encoder = Encoder::new(&mut bytes, width, height);
    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(bytes)
}
fn encode(width: u32, height: u32, animated: bool, color: ColorType) -> TestResult<Vec<u8>> {
    let mut bytes = Vec::new();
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
    Ok(bytes)
}
pub(in super::super) fn replace_png(dir: &Path, id: &str, png: &[u8]) -> TestResult<()> {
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
pub(in super::super) fn forwarding(id: &str, png_hash: &str, revision: u64) -> Value {
    json!({"schema":FORWARDING,"stage_id":id,"png_sha256":png_hash,"pixel_hash":PIXEL_HASH,"root_record_hash":"1".repeat(HASH_LENGTH),"accessibility_snapshot_hash":"3".repeat(HASH_LENGTH),"pass_receipts":[receipt(revision)],"host":{"before":{"kind":"none","binding_epoch":0},"after":{"kind":"none","binding_epoch":0}}})
}
fn receipt(revision: u64) -> Value {
    json!({"root_identity":"root","frame_serial":revision,"presentation_revision":revision,"state_revision":revision,"record_hash":"1".repeat(HASH_LENGTH),"paint_plan_hash":"4".repeat(HASH_LENGTH),"accessibility_snapshot_hash":"3".repeat(HASH_LENGTH),"correlation_fingerprint":"correlation","event_batch_fingerprint":"events","event_cardinality":0,"consumed_once":true})
}
