pub(super) use super::super::fixed_baseline::baseline;
use super::super::{
    baseline_pin::RAW_SHA256,
    fixed_baseline::{RAW_LEN, decode},
};
use crate::source_closure::fingerprint::sha256_hex;
use flate2::{Compression, write::GzEncoder};
use std::io::Write;

fn small_gzip() -> Result<Vec<u8>, String> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(b"baseline")
        .map_err(|error| error.to_string())?;
    encoder.finish().map_err(|error| error.to_string())
}

#[test]
fn versioned_baseline_fixture_has_exact_raw_identity() -> Result<(), String> {
    let raw = baseline()?;
    assert_eq!(raw.len() as u64, RAW_LEN);
    assert_eq!(sha256_hex(&raw), RAW_SHA256);
    Ok(())
}

#[test]
fn fixture_rejects_compressed_identity_corruption() -> Result<(), String> {
    let mut compressed = small_gzip()?;
    let original_hash = sha256_hex(&compressed);
    compressed[0] ^= 1;
    assert!(
        matches!(decode(&compressed, &original_hash, 8, &sha256_hex(b"baseline")),
        Err(error) if error.contains("compressed baseline fixture SHA-256"))
    );
    Ok(())
}

#[test]
fn fixture_decoder_rejects_corrupt_truncated_and_trailing_data() -> Result<(), String> {
    let original = small_gzip()?;
    let mut corrupt = original.clone();
    let crc = corrupt.len() - 8;
    corrupt[crc] ^= 1;
    let truncated = original[..original.len() - 1].to_vec();
    for compressed in [corrupt, truncated] {
        assert!(
            matches!(decode(&compressed, &sha256_hex(&compressed), 8, &sha256_hex(b"baseline")),
            Err(error) if error.contains("decode baseline fixture gzip"))
        );
    }
    let mut trailing = original;
    trailing.push(0);
    assert!(
        matches!(decode(&trailing, &sha256_hex(&trailing), 8, &sha256_hex(b"baseline")),
        Err(error) if error.contains("trailing compressed bytes"))
    );
    Ok(())
}

#[test]
fn fixture_rejects_raw_size_and_hash_mismatch() -> Result<(), String> {
    let compressed = small_gzip()?;
    let compressed_hash = sha256_hex(&compressed);
    let raw_hash = sha256_hex(b"baseline");
    assert_eq!(
        decode(&compressed, &compressed_hash, 8, &raw_hash)?,
        b"baseline"
    );
    for length in [0, 7, 9, RAW_LEN + 1] {
        assert!(
            matches!(decode(&compressed, &compressed_hash, length, &raw_hash),
            Err(error) if error.contains("length"))
        );
    }
    assert!(
        matches!(decode(&compressed, &compressed_hash, 8, &sha256_hex(b"tampered")),
        Err(error) if error.contains("raw SHA-256"))
    );
    Ok(())
}
