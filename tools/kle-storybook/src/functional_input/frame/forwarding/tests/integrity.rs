use super::{TestResult, frame, host};
use crate::artifact_integrity::ArtifactIntegrity;
use std::{fs, io};

#[test]
fn actual_png_tampering_is_rejected_even_when_both_records_still_agree() -> TestResult {
    let (_workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    frame(&mut host)?.write_artifact(&host, output.path(), "proof")?;
    ArtifactIntegrity::verify(output.path(), "proof")?;
    fs::write(output.path().join("proof.png"), b"corrupted actual PNG")?;
    let error = ArtifactIntegrity::verify(output.path(), "proof")
        .err()
        .ok_or("modified PNG accepted")?;
    assert!(matches!(error.downcast_ref::<io::Error>(), Some(error)
        if error.kind() == io::ErrorKind::InvalidData));
    Ok(())
}

#[test]
fn forwarding_record_tampering_is_rejected_without_changing_the_png() -> TestResult {
    let (_workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    frame(&mut host)?.write_artifact(&host, output.path(), "proof")?;
    ArtifactIntegrity::verify(output.path(), "proof")?;
    let path = output.path().join("proof.forwarding.json");
    let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&path)?)?;
    record["png_sha256"] = "0".repeat(super::super::SHA256_HEX_LENGTH).into();
    fs::write(path, serde_json::to_vec(&record)?)?;
    let error = ArtifactIntegrity::verify(output.path(), "proof")
        .err()
        .ok_or("modified forwarding record accepted")?;
    assert!(matches!(error.downcast_ref::<io::Error>(), Some(error)
        if error.kind() == io::ErrorKind::InvalidData));
    Ok(())
}
