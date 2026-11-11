use super::{NULL_NAME_MARKER, NULL_NAME_PREFIX};

pub(super) enum TreeMutation {
    None,
    TrailingByte,
    NullName,
}

pub(super) fn insert_null_name(encoded: &mut [u8]) -> Result<(), String> {
    let mut matches = encoded
        .windows(NULL_NAME_MARKER.len())
        .enumerate()
        .filter(|(_, bytes)| *bytes == NULL_NAME_MARKER);
    let (offset, _) = matches
        .next()
        .ok_or("SDK tree has no null mutation marker")?;
    if matches.next().is_some() {
        return Err("SDK tree has ambiguous null mutation markers".into());
    }
    encoded[offset + NULL_NAME_PREFIX.len()] = 0;
    Ok(())
}
