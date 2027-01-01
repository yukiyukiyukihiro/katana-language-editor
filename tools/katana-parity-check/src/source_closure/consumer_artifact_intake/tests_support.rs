use crate::source_closure::fingerprint::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub(super) use super::tests_fixture::fixture;

pub(super) fn read_evidence(root: &Path) -> Result<Value, String> {
    serde_json::from_slice(
        &fs::read(root.join("kle-consumer-artifact-evidence.json"))
            .map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())
}

pub(super) fn write_evidence(root: &Path, evidence: &Value) -> Result<(), String> {
    fs::write(
        root.join("kle-consumer-artifact-evidence.json"),
        serde_json::to_vec(evidence).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())
}

pub(super) fn plain_hash(bytes: &[u8]) -> String {
    sha256_hex(bytes).trim_start_matches("sha256:").to_owned()
}

pub(super) fn write(root: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    fs::write(root.join(name), bytes).map_err(|error| error.to_string())
}

pub(super) fn write_json(root: &Path, name: &str, value: Value) -> Result<(), String> {
    write(
        root,
        name,
        &serde_json::to_vec(&value).map_err(|error| error.to_string())?,
    )
}
