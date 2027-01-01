use super::{TestResult, frame, host};
use crate::artifact_integrity::ArtifactIntegrity;
use std::{
    fs, io,
    path::Path,
    sync::{Arc, Barrier},
    thread,
};

const PRODUCERS: usize = 2;

#[test]
fn repeated_real_frame_write_preserves_every_existing_stage_byte() -> TestResult {
    let (_workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    frame(&mut host)?.write_artifact(&host, output.path(), "proof")?;
    ArtifactIntegrity::verify(output.path(), "proof")?;
    let before = snapshot(output.path())?;
    let error = frame(&mut host)?
        .write_artifact(&host, output.path(), "proof")
        .err()
        .ok_or("repeated stage write accepted")?;
    assert_occupied(error.as_ref())?;
    assert_eq!(snapshot(output.path())?, before);
    ArtifactIntegrity::verify(output.path(), "proof")?;
    Ok(())
}

#[test]
fn any_existing_stage_file_rejects_before_other_artifacts_are_created() -> TestResult {
    let (_workspace, mut host) = host()?;
    for extension in ["png", "manifest.json", "forwarding.json", "claim"] {
        let output = tempfile::tempdir()?;
        let path = output.path().join(format!("proof.{extension}"));
        fs::write(&path, "retained stage bytes")?;
        let error = frame(&mut host)?
            .write_artifact(&host, output.path(), "proof")
            .err()
            .ok_or("occupied stage accepted")?;
        assert_occupied(error.as_ref())?;
        assert_eq!(fs::read_to_string(path)?, "retained stage bytes");
        assert_eq!(fs::read_dir(output.path())?.count(), 1);
    }
    Ok(())
}

#[test]
fn unsafe_stage_names_reject_before_any_materialization() -> TestResult {
    let (_workspace, mut host) = host()?;
    for stage in ["", ".", "..", "../escape", "nested/name", "bad\\name"] {
        let output = tempfile::tempdir()?;
        let error = frame(&mut host)?
            .write_artifact(&host, output.path(), stage)
            .err()
            .ok_or("unsafe stage accepted")?;
        assert!(matches!(error.downcast_ref::<io::Error>(), Some(error)
            if error.kind() == io::ErrorKind::InvalidData));
        assert_eq!(fs::read_dir(output.path())?.count(), 0);
    }
    Ok(())
}

#[test]
fn concurrent_producers_cannot_both_claim_the_same_stage() -> TestResult {
    let output = tempfile::tempdir()?;
    let results = claim_producers(output.path())?;
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    for result in results {
        if let Err(error) = result {
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        }
    }
    assert_eq!(fs::read_dir(output.path())?.count(), 1);
    Ok(())
}

fn claim_producers(output: &Path) -> TestResult<Vec<io::Result<()>>> {
    let barrier = Arc::new(Barrier::new(PRODUCERS));
    let mut producers = Vec::new();
    for _ in 0..PRODUCERS {
        let path = output.to_owned();
        let barrier = Arc::clone(&barrier);
        producers.push(thread::spawn(move || {
            barrier.wait();
            super::super::prepare(&path, "proof")
        }));
    }
    Ok(producers
        .into_iter()
        .map(|producer| {
            producer
                .join()
                .map_err(|error| format!("stage allocation worker panicked: {error:?}"))
        })
        .collect::<Result<Vec<_>, _>>()?)
}

fn snapshot(output: &Path) -> TestResult<Vec<Vec<u8>>> {
    ["png", "manifest.json", "forwarding.json", "claim"]
        .into_iter()
        .map(|extension| fs::read(output.join(format!("proof.{extension}"))).map_err(Into::into))
        .collect()
}

fn assert_occupied(error: &(dyn std::error::Error + 'static)) -> TestResult {
    let error = error
        .downcast_ref::<io::Error>()
        .ok_or("untyped allocation rejection")?;
    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    Ok(())
}
