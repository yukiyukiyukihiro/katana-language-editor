use super::*;

#[test]
fn metadata_hashes_are_prefixed_sha256_digests() {
    assert_eq!(
        sha256_hex(b"metadata"),
        "sha256:45447b7afbd5e544f7d0f1df0fccd26014d9850130abd3f020b89ff96b82079f"
    );
}

#[test]
fn canonical_metadata_hash_is_stable_across_temporary_roots() {
    let (first, first_bytes) = canonical_metadata_for_root("harness-one", "first");
    let (second, second_bytes) = canonical_metadata_for_root("harness-two", "second");

    assert_eq!(first, second);
    assert_eq!(sha256_hex(&first_bytes), sha256_hex(&second_bytes));
    assert_eq!(first["source"], second["source"]);
    assert_eq!(first["note"], "prefix-is-not-a-path: /tmp/unrelated-suffix");
}

fn canonical_metadata_for_root(
    root_name: &str,
    metadata_name: &str,
) -> (serde_json::Value, Vec<u8>) {
    let root = format!("/tmp/{root_name}");
    let mut metadata = serde_json::json!({
        "workspace_root": root.clone(),
        "target_directory": format!("/tmp/{root_name}/target"),
        "root_id": format!("path+file:///tmp/{root_name}#katana-host-e2e-fixed@0.1.0"),
        "source": "/readonly/katana/crates/katana-core",
        "note": "prefix-is-not-a-path: /tmp/unrelated-suffix"
    });
    let bytes = canonical_metadata_bytes(
        &mut metadata,
        Path::new(&root),
        Path::new(&format!("/tmp/{metadata_name}-metadata.json")),
    )
    .expect("canonical JSON should serialize");
    (metadata, bytes)
}

#[test]
fn canonical_metadata_hash_changes_when_source_path_changes() {
    let mut first = serde_json::json!({"source": "/readonly/katana/crates/katana-core"});
    let mut second = serde_json::json!({"source": "/readonly/katana/crates/katana-ui"});
    let first_bytes = canonical_metadata_bytes(
        &mut first,
        Path::new("/tmp/harness-one"),
        Path::new("/tmp/first-metadata.json"),
    )
    .expect("canonical JSON should serialize");
    let second_bytes = canonical_metadata_bytes(
        &mut second,
        Path::new("/tmp/harness-one"),
        Path::new("/tmp/second-metadata.json"),
    )
    .expect("canonical JSON should serialize");

    assert_ne!(sha256_hex(&first_bytes), sha256_hex(&second_bytes));
}

#[test]
fn canonical_metadata_does_not_replace_a_partial_prefix() {
    let mut metadata = serde_json::json!({
        "value": "/tmp/harness-one-suffix/target",
        "non_path": "prefix /tmp/harness-one/target"
    });
    let bytes = canonical_metadata_bytes(
        &mut metadata,
        Path::new("/tmp/harness-one"),
        Path::new("/tmp/metadata.json"),
    )
    .expect("canonical JSON should serialize");

    assert_eq!(
        bytes,
        br#"{"non_path":"prefix /tmp/harness-one/target","value":"/tmp/harness-one-suffix/target"}"#
    );
}
