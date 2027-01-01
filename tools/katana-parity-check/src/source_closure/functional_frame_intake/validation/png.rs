use super::super::super::fingerprint::digest_bytes_hex;
use png::{BitDepth, ColorType, DecodeOptions, Decoder, Info, Reader};
use sha2::{Digest, Sha256};
use std::io::{BufRead, Cursor, Seek};

pub(super) fn decode(bytes: &[u8], dimensions: (u32, u32), id: &str) -> Result<String, String> {
    let mut cursor = Cursor::new(bytes);
    let mut options = DecodeOptions::default();
    options.set_ignore_checksums(false);
    options.set_skip_ancillary_crc_failures(false);
    let decoder = Decoder::new_with_options(&mut cursor, options);
    let mut reader = decoder
        .read_info()
        .map_err(|error| format!("functional PNG header is invalid: {id}: {error}"))?;
    validate_info(reader.info(), dimensions, id)?;
    let pixel_hash = hash_rows(&mut reader, id)?;
    reader
        .finish()
        .map_err(|error| format!("functional PNG end is invalid: {id}: {error}"))?;
    validate_info(reader.info(), dimensions, id)?;
    drop(reader);
    let expected_end = u64::try_from(bytes.len()).map_err(|_| "PNG length exceeds u64")?;
    if cursor.position() != expected_end {
        return Err(format!("functional PNG has trailing bytes: {id}"));
    }
    Ok(pixel_hash)
}

fn hash_rows(reader: &mut Reader<impl BufRead + Seek>, id: &str) -> Result<String, String> {
    let mut hash = Sha256::new();
    while let Some(row) = reader
        .next_row()
        .map_err(|error| format!("functional PNG decode failed: {id}: {error}"))?
    {
        hash.update(row.data());
    }
    Ok(digest_bytes_hex(&hash.finalize()))
}

fn validate_info(info: &Info<'_>, dimensions: (u32, u32), id: &str) -> Result<(), String> {
    if (info.width, info.height) != dimensions
        || info.animation_control.is_some()
        || info.frame_control.is_some()
        || info.interlaced
        || info.color_type != ColorType::Rgba
        || info.bit_depth != BitDepth::Eight
    {
        return Err(format!("functional PNG dimensions or type mismatch: {id}"));
    }
    Ok(())
}
