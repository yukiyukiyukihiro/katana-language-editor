use std::path::Path;

const FNV_OFFSET_BASIS: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

pub(super) fn workspace_key(path: &Path) -> String {
    let mut value = path.to_string_lossy().into_owned();
    if value.ends_with('/') || value.ends_with('\\') {
        value.pop();
    }
    let hash = value
        .as_bytes()
        .iter()
        .fold(FNV_OFFSET_BASIS, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
        });
    format!("{hash:x}")
}

#[cfg(test)]
#[path = "key_tests.rs"]
mod tests;
