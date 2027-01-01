use super::super::model::{EvidenceStage, KucManifest};
use super::{plain_hash, plain_sha256, safe_file};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

const UNICODE_EVIDENCE_DOMAIN: &[u8] = b"kuc.consumer-artifact.unicode-evidence.v1";

pub(super) fn validate(
    root: &Path,
    stage: &EvidenceStage,
    manifest: &KucManifest,
) -> Result<(), String> {
    let expected_unicode = format!("{}.unicode-evidence.json", stage.stage_id);
    if manifest.unicode_evidence_file != expected_unicode {
        return Err(format!(
            "Unicode evidence path differs for stage: {}",
            stage.stage_id
        ));
    }
    let unicode = safe_file(root, &manifest.unicode_evidence_file, "Unicode evidence")?;
    let unicode_bytes =
        fs::read(&unicode).map_err(|error| format!("Unicode evidence cannot be read: {error}"))?;
    if !plain_sha256(&manifest.unicode_evidence_payload_sha256)
        || plain_hash(&unicode_bytes) != manifest.unicode_evidence_payload_sha256
        || bound_unicode_hash(
            &unicode_bytes,
            stage,
            &manifest.forwarding_receipt_fingerprint,
        ) != manifest.unicode_evidence_hash
    {
        return Err(format!(
            "Unicode evidence binding mismatch: {}",
            stage.stage_id
        ));
    }
    Ok(())
}

fn bound_unicode_hash(bytes: &[u8], stage: &EvidenceStage, receipt: &str) -> String {
    let mut hasher = Sha256::new();
    for field in [
        UNICODE_EVIDENCE_DOMAIN,
        bytes,
        stage.stage_id.as_bytes(),
        stage.leaf_id.as_bytes(),
        &stage.root_revision.to_be_bytes(),
        stage.root_record_hash.as_bytes(),
        stage.accesskit_snapshot_hash.as_bytes(),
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
