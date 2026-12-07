use super::tests_support::{plain_hash, write, write_json};
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::tests_fixture_hash::bound_hash;

const SOURCE_SHA: &str = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const PROFILE_SHA: &str = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const SHA256_HEX_LENGTH: usize = 64;
static FIXTURE_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

pub(super) fn fixture() -> Result<(Vec<u8>, PathBuf), String> {
    let root = std::env::temp_dir().join(format!(
        "consumer-intake-{}-{}-{}",
        std::process::id(),
        nonce()?,
        FIXTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed),
    ));
    fs::create_dir(&root).map_err(|error| error.to_string())?;
    let (stage_a, stage_b) = write_fixture_stages(&root)?;
    write_fixture_evidence(&root, stage_a, stage_b)?;
    let plan = fixture_plan();
    Ok((
        serde_json::to_vec(&plan).map_err(|error| error.to_string())?,
        root,
    ))
}

fn write_fixture_stages(root: &Path) -> Result<(Value, Value), String> {
    let stage_a = write_stage(
        root,
        StageInput {
            index: 0,
            leaf: "leaf-a",
            interaction: "text_input",
            media: b"png-a",
            unicode: b"unicode-a",
            root_byte: 'c',
            accesskit_byte: 'd',
            receipt_byte: 'e',
        },
    )?;
    let stage_b = write_stage(
        root,
        StageInput {
            index: 1,
            leaf: "leaf-b",
            interaction: "search",
            media: b"png-b",
            unicode: b"unicode-b",
            root_byte: 'f',
            accesskit_byte: 'a',
            receipt_byte: 'b',
        },
    )?;
    Ok((stage_a, stage_b))
}

fn write_fixture_evidence(root: &Path, stage_a: Value, stage_b: Value) -> Result<(), String> {
    write_json(
        root,
        "kle-consumer-artifact-evidence.json",
        json!({
            "schema":"kle-consumer-artifact-evidence.v1", "run_id":"run-1",
            "source_closure_sha256":SOURCE_SHA, "profile_fingerprint":PROFILE_SHA,
            "profile_id":"macos-latest", "stages":[stage_a, stage_b]
        }),
    )
}

fn fixture_plan() -> Value {
    json!({
        "schema":"kle.consumer-artifact-plan.v1", "run_id":"run-1",
        "source_closure_sha256":SOURCE_SHA, "profile_fingerprint":PROFILE_SHA,
        "profile_id":"macos-latest", "stages":[
            {"leaf_id":"leaf-a","interaction":"text_input"},
            {"leaf_id":"leaf-b","interaction":"search"}
        ]
    })
}

#[derive(Clone, Copy)]
struct StageInput<'a> {
    index: usize,
    leaf: &'a str,
    interaction: &'a str,
    media: &'a [u8],
    unicode: &'a [u8],
    root_byte: char,
    accesskit_byte: char,
    receipt_byte: char,
}

fn write_stage(root: &Path, input: StageInput<'_>) -> Result<Value, String> {
    let stage = prepare_stage(input);
    write_stage_files(root, input, &stage)?;
    Ok(json!({
        "leaf_id":input.leaf, "interaction":input.interaction, "stage_id":stage.stage_id,
        "media_path":stage.media_path, "media_sha256":plain_hash(input.media),
        "pixel_hash":"a".repeat(SHA256_HEX_LENGTH), "root_record_hash":stage.root_record,
        "accesskit_snapshot_hash":stage.accesskit, "unicode_evidence_hash":stage.unicode_hash,
        "root_revision":stage.revision
    }))
}

struct StageArtifacts {
    stage_id: String,
    revision: u64,
    media_path: String,
    unicode_path: String,
    root_record: String,
    accesskit: String,
    receipt: String,
    unicode_hash: String,
}

fn prepare_stage(input: StageInput<'_>) -> StageArtifacts {
    let stage_id = format!("consumer-stage-{:04}", input.index);
    let revision = input.index as u64 + 1;
    let root_record = input.root_byte.to_string().repeat(SHA256_HEX_LENGTH);
    let accesskit = input.accesskit_byte.to_string().repeat(SHA256_HEX_LENGTH);
    let receipt = input.receipt_byte.to_string().repeat(SHA256_HEX_LENGTH);
    let unicode_hash = bound_hash(
        input.unicode,
        &stage_id,
        input.leaf,
        revision,
        &root_record,
        &accesskit,
        &receipt,
    );
    StageArtifacts {
        media_path: format!("{stage_id}.png"),
        unicode_path: format!("{stage_id}.unicode-evidence.json"),
        stage_id,
        revision,
        root_record,
        accesskit,
        receipt,
        unicode_hash,
    }
}

fn write_stage_files(
    root: &Path,
    input: StageInput<'_>,
    stage: &StageArtifacts,
) -> Result<(), String> {
    write(root, &stage.media_path, input.media)?;
    write(root, &stage.unicode_path, input.unicode)?;
    write_json(
        root,
        &format!("{}.consumer-artifact.json", stage.stage_id),
        stage_manifest(input, stage),
    )
}

fn stage_manifest(input: StageInput<'_>, stage: &StageArtifacts) -> Value {
    json!({
            "schema":"kuc.consumer-full-editor-artifact.v1", "schema_version":1,
            "stage_id":stage.stage_id, "leaf_id":input.leaf, "root_revision":stage.revision,
            "png_sha256":plain_hash(input.media), "pixel_hash":"a".repeat(SHA256_HEX_LENGTH),
            "root_record_hash":stage.root_record, "accesskit_snapshot_hash":stage.accesskit,
            "unicode_evidence_hash":stage.unicode_hash,
            "unicode_evidence_payload_sha256":plain_hash(input.unicode),
            "unicode_evidence_file":stage.unicode_path,
            "forwarding_receipt_fingerprint":stage.receipt
    })
}

fn nonce() -> Result<u128, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .map_err(|error| error.to_string())
}
