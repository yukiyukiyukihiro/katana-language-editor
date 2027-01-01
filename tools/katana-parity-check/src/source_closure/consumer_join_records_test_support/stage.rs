use std::path::Path;

use serde_json::json;

use super::{HASH_LEN, bound_hash, plain_hash, write, write_json};

pub(super) struct StageHashes {
    root_record: String,
    accesskit: String,
    receipt: String,
    unicode_hash: String,
}

pub(super) fn artifact_hashes(
    stage_id: &str,
    leaf_id: &str,
    unicode: &[u8],
    receipt_byte: char,
) -> StageHashes {
    let root_record = "c".repeat(HASH_LEN);
    let accesskit = "d".repeat(HASH_LEN);
    let receipt = receipt_byte.to_string().repeat(HASH_LEN);
    let unicode_hash = bound_hash(
        unicode,
        stage_id,
        leaf_id,
        &root_record,
        &accesskit,
        &receipt,
    );
    StageHashes {
        root_record,
        accesskit,
        receipt,
        unicode_hash,
    }
}

pub(super) fn write_stage_artifact(
    root: &Path,
    stage_id: &str,
    leaf_id: &str,
    media: &[u8],
    unicode: &[u8],
    hashes: &StageHashes,
) -> Result<(), String> {
    write(root, &format!("{}.png", stage_id), media)?;
    write(
        root,
        &format!("{}.unicode-evidence.json", stage_id),
        unicode,
    )?;
    write_json(
        root,
        &format!("{}.consumer-artifact.json", stage_id),
        json!({
            "schema":"kuc.consumer-full-editor-artifact.v1", "schema_version":1,
            "stage_id":stage_id, "leaf_id":leaf_id, "root_revision":1,
            "png_sha256":plain_hash(media), "pixel_hash":"a".repeat(HASH_LEN),
            "root_record_hash":hashes.root_record, "accesskit_snapshot_hash":hashes.accesskit,
            "unicode_evidence_hash":hashes.unicode_hash,
            "unicode_evidence_payload_sha256":plain_hash(unicode),
            "unicode_evidence_file":format!("{}.unicode-evidence.json", stage_id),
            "forwarding_receipt_fingerprint":hashes.receipt
        }),
    )
}

pub(super) fn consumer_evidence_value(
    profile_id: &str,
    stage_id: &str,
    leaf_id: &str,
    interaction: &str,
    media: &[u8],
    hashes: &StageHashes,
) -> serde_json::Value {
    json!({
        "schema":"kle-consumer-artifact-evidence.v1", "run_id":"run-1",
        "source_closure_sha256":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "profile_fingerprint":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "profile_id":profile_id, "stages":[{
            "leaf_id":leaf_id, "interaction":interaction, "stage_id":stage_id,
            "media_path":format!("{}.png", stage_id), "media_sha256":plain_hash(media),
            "pixel_hash":"a".repeat(HASH_LEN), "root_record_hash":hashes.root_record,
            "accesskit_snapshot_hash":hashes.accesskit, "unicode_evidence_hash":hashes.unicode_hash,
            "root_revision":1
        }]
    })
}
