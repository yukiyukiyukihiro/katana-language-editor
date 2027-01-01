use sha2::{Digest, Sha256};

pub(super) fn bound_hash(
    bytes: &[u8],
    stage: &str,
    leaf: &str,
    revision: u64,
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
        &revision.to_be_bytes(),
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
