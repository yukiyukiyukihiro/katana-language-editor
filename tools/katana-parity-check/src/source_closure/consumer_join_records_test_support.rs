use crate::source_closure::artifact_model::LeafManifestArtifact;
use crate::source_closure::consumer_artifact_intake::{
    ConsumerArtifactIntake, ValidatedConsumerArtifact,
};
use crate::source_closure::fingerprint::sha256_hex;
use serde::de::DeserializeOwned;
use serde_json::json;
use sha2::{Digest, Sha256};

#[path = "consumer_join_records_test_support/stage.rs"]
mod stage;

use stage::{artifact_hashes, consumer_evidence_value, write_stage_artifact};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
pub(super) const HASH_LEN: usize = 64;
static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);
pub(super) fn artifact(
    profile_id: &str,
    stage_id: &str,
) -> Result<(ValidatedConsumerArtifact, PathBuf), String> {
    let receipt_byte = match profile_id {
        "macos-latest" => 'e',
        "windows-latest" => 'f',
        _ => 'g',
    };
    artifact_for_leaf(profile_id, stage_id, "leaf-a", "text_input", receipt_byte)
}
pub(super) fn artifact_for_leaf(
    profile_id: &str,
    stage_id: &str,
    leaf_id: &str,
    interaction: &str,
    receipt_byte: char,
) -> Result<(ValidatedConsumerArtifact, PathBuf), String> {
    let root = write_test_artifact(profile_id, stage_id, leaf_id, interaction, receipt_byte)?;
    let plan = consumer_plan_bytes(profile_id, leaf_id, interaction)?;
    Ok((
        ConsumerArtifactIntake::validate_profile_artifact(&plan, &root)?,
        root,
    ))
}
fn write_test_artifact(
    profile_id: &str,
    stage_id: &str,
    leaf_id: &str,
    interaction: &str,
    receipt_byte: char,
) -> Result<PathBuf, String> {
    let root = temp_dir(&format!("records-artifact-{}-{}", profile_id, stage_id))?;
    write_artifact_evidence(
        &root,
        profile_id,
        stage_id,
        leaf_id,
        interaction,
        receipt_byte,
    )?;
    Ok(root)
}

fn write_artifact_evidence(
    root: &Path,
    profile_id: &str,
    stage_id: &str,
    leaf_id: &str,
    interaction: &str,
    receipt_byte: char,
) -> Result<(), String> {
    let media = b"png-a";
    let unicode = b"unicode-a";
    let hashes = artifact_hashes(stage_id, leaf_id, unicode, receipt_byte);
    write_stage_artifact(root, stage_id, leaf_id, media, unicode, &hashes)?;
    let evidence =
        consumer_evidence_value(profile_id, stage_id, leaf_id, interaction, media, &hashes);
    write_json(root, "kle-consumer-artifact-evidence.json", evidence)
}

fn consumer_plan_bytes(
    profile_id: &str,
    leaf_id: &str,
    interaction: &str,
) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&json!({
        "schema":"kle.consumer-artifact-plan.v1", "run_id":"run-1",
        "source_closure_sha256":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "profile_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "profile_id":profile_id, "stages":[{"leaf_id":leaf_id,"interaction":interaction}]
    })).map_err(|error| error.to_string())
}

pub(super) fn artifact_with_receipt(
    profile_id: &str,
    stage_id: &str,
    receipt_byte: char,
) -> Result<(ValidatedConsumerArtifact, PathBuf), String> {
    artifact_for_leaf(profile_id, stage_id, "leaf-a", "text_input", receipt_byte)
}
#[path = "consumer_join_records_test_support/manifest.rs"]
mod manifest;
pub(super) fn manifest() -> Result<(LeafManifestArtifact, PathBuf), String> {
    manifest::manifest()
}
pub(super) fn manifest_for(
    leaf_id: &str,
    profiles: &[&str],
) -> Result<(LeafManifestArtifact, PathBuf), String> {
    manifest::manifest_for(leaf_id, profiles)
}
pub(super) fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    serde_json::from_slice(&fs::read(path).map_err(|error| error.to_string())?)
        .map_err(|error| error.to_string())
}

pub(super) fn temp_dir(label: &str) -> Result<PathBuf, String> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!("kle-{}-{}-{}", label, nonce, id));
    fs::create_dir(&path).map_err(|error| error.to_string())?;
    Ok(path)
}

pub(super) fn cleanup(path: PathBuf) -> Result<(), String> {
    fs::remove_dir_all(path).map_err(|error| error.to_string())
}

fn write(root: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    fs::write(root.join(name), bytes).map_err(|error| error.to_string())
}

fn write_json(root: &Path, name: &str, value: serde_json::Value) -> Result<(), String> {
    write(
        root,
        name,
        &serde_json::to_vec(&value).map_err(|error| error.to_string())?,
    )
}

fn plain_hash(bytes: &[u8]) -> String {
    sha256_hex(bytes).trim_start_matches("sha256:").to_owned()
}

fn bound_hash(
    bytes: &[u8],
    stage: &str,
    leaf: &str,
    root: &str,
    accesskit: &str,
    receipt: &str,
) -> String {
    let mut hasher = Sha256::new();
    for field in [
        b"kuc.consumer-artifact.unicode-evidence.v1".as_slice(),
        bytes,
        stage.as_bytes(),
        leaf.as_bytes(),
        &1_u64.to_be_bytes(),
        root.as_bytes(),
        accesskit.as_bytes(),
        receipt.as_bytes(),
    ] {
        hasher.update((field.len() as u64).to_be_bytes());
        hasher.update(field);
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
