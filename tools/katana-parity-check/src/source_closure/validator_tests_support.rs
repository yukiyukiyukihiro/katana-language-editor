use super::*;

pub(super) fn validation_error_message<T>(
    result: Result<T, String>,
    message: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    match result {
        Ok(_) => Err(Box::new(std::io::Error::other(message.to_string()))),
        Err(error) => Ok(error),
    }
}

pub(super) fn unique_temp_dir(
    prefix: &str,
) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let suffix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    Ok(std::env::temp_dir().join(format!("{prefix}-{suffix}")))
}

pub(super) fn reject_leaf_change(
    case: &str,
    mutate: impl FnOnce(&mut LeafManifestArtifact),
    expected: &[&str],
) -> TestResult {
    let dir = unique_temp_dir(case)?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf_root: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    mutate(&mut leaf_root);
    write_file(&paths.leaf_manifest, &leaf_root)?;
    let rejection =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Full);
    let message = validation_error_message(rejection, case)?;
    for reason in expected {
        assert!(message.contains(reason), "{case}: {message}");
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

pub(super) fn reject_execution_change(
    case: &str,
    mutate: impl FnOnce(&mut ExecutionRecordArtifact),
    expected: &str,
) -> TestResult {
    let dir = unique_temp_dir(case)?;
    let paths = complete_artifacts(&dir)?;
    let mut root: ExecutionRecordArtifact = read_artifact(&paths.execution_record)?;
    mutate(&mut root);
    write_file(&paths.execution_record, &root)?;
    let rejection =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Full);
    let message = validation_error_message(rejection, case)?;
    assert!(message.contains(expected), "{case}: {message}");
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

pub(super) fn reject_story_change(
    case: &str,
    mutate: impl FnOnce(&std::path::Path, &mut StorybookArtifacts) -> TestResult,
    expected: &str,
    mode: Option<ArtifactValidationMode>,
) -> TestResult {
    let dir = unique_temp_dir(case)?;
    let paths = complete_artifacts(&dir)?;
    let mut root: StorybookArtifacts = read_artifact(&paths.storybook_artifacts)?;
    mutate(&dir, &mut root)?;
    write_file(&paths.storybook_artifacts, &root)?;
    let rejection = match mode {
        Some(mode) => SourceClosureArtifactValidator::validate_for_mode(&paths, mode),
        None => SourceClosureArtifactValidator::validate(&paths),
    };
    let message = validation_error_message(rejection, case)?;
    assert!(message.contains(expected), "{case}: {message}");
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

pub(super) fn reject_full_downstream() -> Result<String, Box<dyn std::error::Error>> {
    let dir = unique_temp_dir("katana-parity-source-closure-full-downstream")?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf_root: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    leaf_root.leafs[0].host_e2e.state = KatanaHostE2eState::DownstreamRequired;
    leaf_root.leafs[0].execution_id = None;
    write_file(&paths.leaf_manifest, &leaf_root)?;
    let mut execution_root: ExecutionRecordArtifact = read_artifact(&paths.execution_record)?;
    execution_root.executions.clear();
    write_file(&paths.execution_record, &execution_root)?;

    let result =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Full);
    let message = validation_error_message(result, "expected full host E2E rejection")?;
    std::fs::remove_dir_all(dir)?;
    Ok(message)
}

pub(super) fn reject_rc_host_claim() -> Result<String, Box<dyn std::error::Error>> {
    let dir = unique_temp_dir("katana-parity-source-closure-rc-host-claim")?;
    let paths = complete_artifacts(&dir)?;

    let result =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Rc);
    let message = validation_error_message(result, "expected RC host execution rejection")?;
    std::fs::remove_dir_all(dir)?;
    Ok(message)
}

#[cfg(unix)]
pub(super) fn reject_symlink_candidate() -> Result<String, Box<dyn std::error::Error>> {
    use std::os::unix::fs::symlink;

    let fixture = FixtureBuilder::root()?;
    let paths = complete_artifacts(fixture.path())?;
    let outside = fixture.path().join("outside-kle-release-evidence.json");
    std::fs::write(&outside, b"{}")?;
    symlink(&outside, &paths.kle_release_evidence)?;

    let result = SourceClosureArtifactValidator::validate_for_mode(
        &paths,
        ArtifactValidationMode::KleRelease,
    );
    let message = validation_error_message(result, "expected symlink candidate rejection")?;
    Ok(message)
}

pub(super) fn reject_profile_mismatch() -> Result<String, Box<dyn std::error::Error>> {
    let dir = unique_temp_dir("katana-parity-source-closure-profile-mismatch")?;
    let paths = complete_artifacts(&dir)?;
    let mut action_root: ActionOriginsArtifact = read_artifact(&paths.action_origins)?;
    action_root.actions[0].active_profile_ids = vec!["ubuntu-latest".to_string()];
    write_file(&paths.action_origins, &action_root)?;

    let result =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Full);
    let message = validation_error_message(result, "expected profile mismatch rejection")?;
    std::fs::remove_dir_all(dir)?;
    Ok(message)
}
