use crate::source_closure::fingerprint::sha256_hex;
use serde::Serialize;

pub(super) fn canonical<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    super::super::super::generation::canonical(value)
}

pub(super) fn hash<T: Serialize>(value: &T) -> Result<String, String> {
    Ok(sha256_hex(&canonical(value)?))
}

pub(super) fn digest<T: Serialize>(domain: &str, value: &T) -> Result<String, String> {
    super::super::identity::digest(domain, value)
}

pub(super) fn same<T: Serialize>(name: &str, expected: &T, actual: &T) -> Result<(), String> {
    if canonical(expected)? != canonical(actual)? {
        return Err(format!(
            "{name} differs from independent semantic reconstruction"
        ));
    }
    Ok(())
}
