use super::*;

#[test]
fn rejects_storybook_profile_only_covered_at_wrong_stage() -> TestResult {
    let dir = unique_temp_dir("katana-parity-storybook-wrong-stage-profile")?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf_root: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    leaf_root.leafs[0].storybook_stage_id = "declared-stage".to_string();
    write_file(&paths.leaf_manifest, &leaf_root)?;

    let result =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Full);
    let message = validation_error_message(result, "expected wrong-stage profile rejection")?;
    assert!(message.contains("storybook-artifacts is missing declared stage"));
    assert!(message.contains("storybook-artifacts is missing required profile"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn rejects_surplus_canonical_profile_on_subset_leaf() -> TestResult {
    let dir = unique_temp_dir("katana-parity-storybook-surplus-profile")?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf_root: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    leaf_root.leafs[0].required_profile_ids.truncate(1);
    write_file(&paths.leaf_manifest, &leaf_root)?;

    let result =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Full);
    let message = validation_error_message(result, "expected surplus profile rejection")?;
    assert!(message.contains("storybook-artifacts has undeclared profile"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn accepts_multiple_frames_for_valid_leaf_stage_profile_pair() -> TestResult {
    let dir = unique_temp_dir("katana-parity-storybook-multiple-frames")?;
    let paths = complete_artifacts(&dir)?;
    let leaf_root: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    let executions: ExecutionRecordArtifact = read_artifact(&paths.execution_record)?;
    let mut story_root: StorybookArtifacts = read_artifact(&paths.storybook_artifacts)?;
    let mut second_frame = story_root.artifacts[0].clone();
    second_frame.story_id = "story-format-bold-macos-latest-second".to_string();
    second_frame.frame_record_id = "frame-format-bold-macos-latest-second".to_string();
    second_frame.media_path = "media/story-format-bold-macos-second-1.png".to_string();
    story_root.artifacts.push(second_frame);
    let leaf_ids = leaf_root
        .leafs
        .iter()
        .map(|leaf| leaf.leaf_id.clone())
        .collect();
    let mut errors = Vec::new();
    crate::source_closure::execution_validation::validate(
        &executions,
        &story_root,
        &leaf_root,
        &leaf_ids,
        ArtifactValidationMode::Full,
        &mut errors,
    );
    assert!(errors.is_empty(), "{errors:?}");
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
