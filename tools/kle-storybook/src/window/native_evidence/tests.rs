use super::{CHALLENGE_HEX_LENGTH, NativeEvidenceCapture, SEED};
use std::{fs, io};

#[test]
fn accepts_only_a_fresh_output_and_rejects_an_unobserved_run() -> io::Result<()> {
    let workspace = tempfile::tempdir()?;
    fs::write(workspace.path().join("document.md"), SEED)?;
    let run_directory = tempfile::tempdir()?;
    let output = run_directory.path().join("observation");
    let challenge = "a".repeat(CHALLENGE_HEX_LENGTH);
    let evidence =
        NativeEvidenceCapture::new(workspace.path(), output.clone(), challenge.clone(), None)?;
    assert!(evidence.require_finished().is_err());
    assert!(NativeEvidenceCapture::new(workspace.path(), output.clone(), challenge, None).is_err());
    Ok(())
}

#[test]
fn invalid_challenge_or_fixture_cannot_create_observation_directory() -> io::Result<()> {
    let workspace = tempfile::tempdir()?;
    fs::write(workspace.path().join("document.md"), SEED)?;
    let run_directory = tempfile::tempdir()?;
    let output = run_directory.path().join("observation");
    assert!(
        NativeEvidenceCapture::new(workspace.path(), output.clone(), "stale".into(), None).is_err()
    );
    fs::write(workspace.path().join("other.md"), SEED)?;
    let challenge = "a".repeat(CHALLENGE_HEX_LENGTH);
    assert!(NativeEvidenceCapture::new(workspace.path(), output.clone(), challenge, None).is_err());
    assert!(!output.exists());
    Ok(())
}
