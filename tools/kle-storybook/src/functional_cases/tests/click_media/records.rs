use super::{Class, FunctionalRunState, InputFailure, TestResult};
use crate::host_types::StorybookHost;
use serde_json::Value;
use std::{fs, path::Path};

pub(super) fn capture(
    host: &mut StorybookHost,
    output: &Path,
    identity: &'static str,
    class: Class,
) -> Result<Vec<String>, InputFailure> {
    let mut stages = Vec::new();
    host.input_click_observed(identity, class, |host, frame| {
        let stage = format!("input-{:03}", stages.len());
        frame
            .write_artifact(host, output, &stage)
            .map_err(InputFailure::Artifact)?;
        stages.push(stage);
        Ok(())
    })?;
    Ok(stages)
}

pub(super) fn settle(host: &mut StorybookHost, output: &Path) -> TestResult {
    let frame = host.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    frame.write_artifact(host, output, "settled")?;
    Ok(())
}

pub(super) fn verify(output: &Path, stages: &[String]) -> TestResult {
    let last = stages.last().ok_or("click has no observed input frames")?;
    let settled = read(output, "settled")?;
    let input = read(output, last)?;
    assert_eq!(input["host"]["after"]["kind"].as_str(), Some("text"));
    assert_eq!(input["host"]["after"], settled["host"]["before"]);
    assert_eq!(settled["host"]["before"], settled["host"]["after"]);
    let root = root(&settled)?.to_owned();
    let mut previous = None;
    for stage in stages.iter().map(String::as_str).chain(["settled"]) {
        crate::artifact_integrity::ArtifactIntegrity::verify(output, stage)?;
        let record = read(output, stage)?;
        verify_receipts(&record, &root, &mut previous)?;
    }
    Ok(())
}

fn read(output: &Path, stage: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let bytes = fs::read(output.join(format!("{stage}.forwarding.json")))?;
    Ok(serde_json::from_slice(&bytes)?)
}

fn root(record: &Value) -> Result<&str, Box<dyn std::error::Error>> {
    let receipts = record["pass_receipts"]
        .as_array()
        .ok_or("receipt list missing")?;
    let identity = receipts.first().ok_or("empty receipts")?["root_identity"]
        .as_str()
        .ok_or("root identity missing")?;
    if identity.is_empty() {
        return Err("empty root identity".into());
    }
    Ok(identity)
}

fn verify_receipts(record: &Value, root: &str, previous: &mut Option<u64>) -> TestResult {
    let receipts = record["pass_receipts"]
        .as_array()
        .ok_or("receipt list missing")?;
    assert!(!receipts.is_empty());
    for receipt in receipts {
        assert_eq!(receipt["root_identity"].as_str(), Some(root));
        assert_eq!(receipt["consumed_once"].as_bool(), Some(true));
        let revision = receipt["presentation_revision"]
            .as_u64()
            .ok_or("revision missing")?;
        assert!(previous.is_none_or(|value| revision > value));
        *previous = Some(revision);
    }
    Ok(())
}
