use super::support::{
    HASH_LENGTH, HEIGHT, WIDTH, encoded_png, encoded_rgb8_png, fixture, replace_png, run,
};
use serde_json::{Value, json};
use std::fs;

type TestResult<T> = Result<T, Box<dyn std::error::Error>>;
const IEND_CHUNK_SIZE: usize = 12;
const CRC_SIZE: usize = 4;

fn rejects(dir: &std::path::Path, bytes: &[u8]) -> TestResult<String> {
    replace_png(dir, "in", bytes)?;
    let Err(error) = run(dir) else {
        return Err("malformed PNG was accepted".into());
    };
    Ok(error)
}

#[test]
fn rejects_invalid_png_signature() -> TestResult<()> {
    let (dir, _, _) = fixture()?;
    assert!(rejects(dir.path(), b"not a png")?.contains("PNG header is invalid"));
    Ok(())
}

#[test]
fn rejects_truncated_png_data() -> TestResult<()> {
    let valid = encoded_png(WIDTH, HEIGHT, false)?;
    let (dir, _, _) = fixture()?;
    assert!(rejects(dir.path(), &valid[..valid.len() - IEND_CHUNK_SIZE])?.contains("PNG"));
    let (dir, _, _) = fixture()?;
    assert!(
        rejects(
            dir.path(),
            &valid[..valid.len() - IEND_CHUNK_SIZE - CRC_SIZE]
        )?
        .contains("PNG")
    );
    Ok(())
}

#[test]
fn rejects_png_dimension_and_type_mismatches() -> TestResult<()> {
    let valid = encoded_png(HEIGHT, WIDTH, false)?;
    let (dir, _, _) = fixture()?;
    assert!(rejects(dir.path(), &valid)?.contains("dimensions or type mismatch"));
    let animated = encoded_png(WIDTH, HEIGHT, true)?;
    let (dir, _, _) = fixture()?;
    assert!(rejects(dir.path(), &animated)?.contains("dimensions or type mismatch"));
    Ok(())
}

#[test]
fn rejects_rgb8_png_from_public_encoder() -> TestResult<()> {
    let rgb = encoded_rgb8_png(WIDTH, HEIGHT)?;
    let (dir, _, _) = fixture()?;
    let error = rejects(dir.path(), &rgb)?;
    assert!(
        error.contains("functional PNG dimensions or type mismatch: in"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn rejects_matching_forged_manifest_and_forwarding_pixel_hashes() -> TestResult<()> {
    let (dir, _, _) = fixture()?;
    for file in ["in.manifest.json", "in.forwarding.json"] {
        let path = dir.path().join(file);
        let mut value: Value = serde_json::from_slice(&fs::read(&path)?)?;
        value["pixel_hash"] = json!("2".repeat(HASH_LENGTH));
        fs::write(path, value.to_string())?;
    }

    let error = run(dir.path())
        .err()
        .ok_or("forged pixel hash was accepted")?;
    assert!(
        error.contains("functional PNG pixel hash mismatch: in"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn rejects_corrupt_ihdr_crc_during_png_header_decode() -> TestResult<()> {
    let valid = encoded_png(WIDTH, HEIGHT, false)?;
    let (dir, _, _) = fixture()?;
    let mut damaged = valid.clone();
    const IHDR_CRC_START: usize = 29;
    damaged[IHDR_CRC_START] ^= 1;
    let error = rejects(dir.path(), &damaged)?;
    assert!(
        error.contains("PNG header is invalid"),
        "unexpected error: {error}"
    );
    assert!(
        error.to_ascii_lowercase().contains("crc"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn rejects_trailing_png_bytes() -> TestResult<()> {
    let valid = encoded_png(WIDTH, HEIGHT, false)?;
    let (dir, _, _) = fixture()?;
    let mut trailing = valid.clone();
    trailing.extend_from_slice(b"trailing");
    assert!(rejects(dir.path(), &trailing)?.contains("trailing bytes"));
    Ok(())
}

#[test]
fn rejects_corrupt_terminal_chunk_crc() -> TestResult<()> {
    let mut damaged = encoded_png(WIDTH, HEIGHT, false)?;
    let crc = damaged.len() - CRC_SIZE;
    damaged[crc] ^= 1;
    let (dir, _, _) = fixture()?;
    let error = rejects(dir.path(), &damaged)?;
    assert!(
        error.contains("PNG end is invalid"),
        "unexpected error: {error}"
    );
    assert!(
        error.to_ascii_lowercase().contains("crc"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn rejects_corrupt_ancillary_chunk_crc_instead_of_skipping_it() -> TestResult<()> {
    let mut damaged = encoded_png(WIDTH, HEIGHT, false)?;
    let crc = damaged.len() - IEND_CHUNK_SIZE - CRC_SIZE;
    damaged[crc] ^= 1;
    let (dir, _, _) = fixture()?;
    let error = rejects(dir.path(), &damaged)?;
    assert!(
        error.contains("PNG end is invalid"),
        "unexpected error: {error}"
    );
    assert!(
        error.to_ascii_lowercase().contains("crc"),
        "unexpected error: {error}"
    );
    Ok(())
}

#[test]
fn accepts_hash_consistent_valid_png() -> TestResult<()> {
    let (dir, _, _) = fixture()?;
    let bytes = fs::read(dir.path().join("in.png"))?;
    replace_png(dir.path(), "in", &bytes)?;
    run(dir.path())?;
    Ok(())
}
