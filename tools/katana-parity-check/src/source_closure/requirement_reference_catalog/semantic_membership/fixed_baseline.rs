use std::io::Read;

use flate2::bufread::GzDecoder;

use crate::source_closure::fingerprint::sha256_hex;

const COMPRESSED: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/semantic-membership/requirement-bindings.json.gz"
));
const COMPRESSED_SHA256: &str =
    "sha256:71817f6d4505e18c405c121d8d14f635a85460e082a00972771c90fe8aa7513d";
pub(super) const RAW_LEN: u64 = 106048047;
use super::baseline_pin::RAW_SHA256;

pub(super) fn baseline() -> Result<Vec<u8>, String> {
    decode(COMPRESSED, COMPRESSED_SHA256, RAW_LEN, RAW_SHA256)
}

pub(super) fn decode(
    compressed: &[u8],
    compressed_sha256: &str,
    raw_len: u64,
    raw_sha256: &str,
) -> Result<Vec<u8>, String> {
    if sha256_hex(compressed) != compressed_sha256 {
        return Err("compressed baseline fixture SHA-256 differs".into());
    }
    if raw_len > RAW_LEN {
        return Err("baseline fixture exceeds fixed raw length limit".into());
    }
    let mut decoder = GzDecoder::new(compressed);
    let mut raw = Vec::new();
    decoder
        .by_ref()
        .take(raw_len + 1)
        .read_to_end(&mut raw)
        .map_err(|error| format!("decode baseline fixture gzip: {error}"))?;
    if raw.len() as u64 != raw_len {
        return Err("baseline fixture raw length differs".into());
    }
    if !decoder.into_inner().is_empty() {
        return Err("baseline fixture has trailing compressed bytes".into());
    }
    if sha256_hex(&raw) != raw_sha256 {
        return Err("baseline fixture raw SHA-256 differs".into());
    }
    Ok(raw)
}
