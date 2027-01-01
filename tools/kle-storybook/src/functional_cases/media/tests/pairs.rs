use super::support::{args, fixture};
use super::{Doc, MediaResult, ORIGINAL, PreparedMedia, StorybookHost};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path};

#[test]
fn same_root_media_requires_actual_ime_effect_and_public_writer_success() -> MediaResult {
    let (directory, root) = fixture()?;
    let path = directory.path().join("media");
    let prepared = PreparedMedia::prepare(&args(&root, &path)?)?;
    let mut host = StorybookHost::functional_workspace(&root)?;
    let artifact = prepared.write(&mut host)?;
    let expected = PreparedMedia::stage_count();
    assert_eq!(artifact.manifest().source_frame_count, expected);
    assert_eq!(artifact.manifest().decoded_frame_count, expected);
    assert_capture_pairs(&path)?;
    host.expect_document("media final owner", &root, Doc::TYPED)?;
    host.expect_case_disk(&root, ORIGINAL)?;
    assert!(!path.join("search-motion-evidence.txt").exists());
    Ok(())
}

fn assert_capture_pairs(path: &Path) -> MediaResult {
    let pairs = super::index::read(path)?;
    let expected = ["original", "selected", "preedit", "commit", "resize"];
    assert_eq!(pairs.len(), expected.len());
    let mut seen = BTreeSet::new();
    let mut sequence = ReceiptSequence::default();
    for (pair, name) in pairs.iter().zip(expected) {
        assert_eq!(pair["semantic_stage"].as_str(), Some(name));
        assert_pair(path, pair, name, &mut seen, &mut sequence)?;
    }
    assert_eq!(seen.len(), PreparedMedia::stage_count());
    Ok(())
}

fn assert_pair(
    path: &Path,
    pair: &Value,
    name: &str,
    seen: &mut BTreeSet<String>,
    sequence: &mut ReceiptSequence,
) -> MediaResult {
    let input_id = pair["input_stage"]
        .as_str()
        .ok_or("input stage ID missing")?;
    let settled_id = pair["settled_stage"]
        .as_str()
        .ok_or("settled stage ID missing")?;
    for id in [input_id, settled_id] {
        assert!(!id.is_empty());
        assert!(seen.insert(id.to_owned()), "reused frame ID: {id}");
        crate::artifact_integrity::ArtifactIntegrity::verify(path, id)?;
    }
    assert_dimensions(path, input_id, settled_id, &pair["dimensions"])?;
    let input = read(path, input_id, "forwarding.json")?;
    let settled = read(path, settled_id, "forwarding.json")?;
    assert_receipts(&input, &settled, sequence)?;
    assert_eq!(input["host"]["after"], settled["host"]["before"]);
    assert_eq!(settled["host"]["before"], settled["host"]["after"]);
    if name == "commit" {
        assert_commit(&input)?;
    }
    Ok(())
}

fn read(path: &Path, stage: &str, extension: &str) -> MediaResult<Value> {
    let bytes = fs::read(path.join(format!("{stage}.{extension}")))?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn assert_dimensions(
    path: &Path,
    input_id: &str,
    settled_id: &str,
    dimensions: &Value,
) -> MediaResult {
    let input = read(path, input_id, "manifest.json")?;
    let settled = read(path, settled_id, "manifest.json")?;
    let dimensions = dimensions.as_array().ok_or("index dimensions missing")?;
    let [width, height] = dimensions.as_slice() else {
        return Err("invalid dimensions".into());
    };
    for (field, recorded) in [("width", width), ("height", height)] {
        let dimension = input[field].as_u64().ok_or("missing input dimension")?;
        assert!(dimension > 0);
        assert_eq!(Some(dimension), settled[field].as_u64());
        assert_eq!(Some(dimension), recorded.as_u64());
    }
    Ok(())
}

fn assert_receipts(input: &Value, settled: &Value, sequence: &mut ReceiptSequence) -> MediaResult {
    let inputs = input["pass_receipts"].as_array().ok_or("input receipts")?;
    let results = settled["pass_receipts"]
        .as_array()
        .ok_or("settled receipts")?;
    if inputs.is_empty() || results.is_empty() {
        return Err("empty pass receipts".into());
    }
    for receipt in inputs.iter().chain(results) {
        assert_eq!(receipt["consumed_once"].as_bool(), Some(true));
        sequence.record(receipt)?;
    }
    Ok(())
}

#[derive(Default)]
struct ReceiptSequence {
    root: Option<String>,
    frame_serial: Option<u64>,
    presentation_revision: Option<u64>,
}

impl ReceiptSequence {
    fn record(&mut self, receipt: &Value) -> MediaResult {
        let root = receipt["root_identity"]
            .as_str()
            .ok_or("missing receipt root")?;
        assert!(!root.is_empty());
        if let Some(expected) = &self.root {
            assert_eq!(root, expected);
        } else {
            self.root = Some(root.to_owned());
        }
        let frame = receipt["frame_serial"]
            .as_u64()
            .ok_or("missing receipt frame")?;
        let revision = receipt["presentation_revision"]
            .as_u64()
            .ok_or("missing receipt revision")?;
        if let Some(previous) = self.frame_serial {
            assert!(frame > previous);
        }
        if let Some(previous) = self.presentation_revision {
            assert!(revision > previous);
        }
        self.frame_serial = Some(frame);
        self.presentation_revision = Some(revision);
        Ok(())
    }
}

fn assert_commit(input: &Value) -> MediaResult {
    let before = &input["host"]["before"];
    let after = &input["host"]["after"];
    assert_eq!(before["kind"].as_str(), Some("text"));
    assert_eq!(after["kind"].as_str(), Some("text"));
    let undo_before = before["undo_len"].as_u64().ok_or("prior undo count")?;
    let undo_after = after["undo_len"].as_u64().ok_or("resulting undo count")?;
    assert_eq!(undo_after, undo_before + 1);
    Ok(())
}
