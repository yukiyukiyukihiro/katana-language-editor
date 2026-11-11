use super::super::{
    ArtifactValidationMode, LeafManifestArtifact, SourceClosureArtifactValidator, TestResult,
    complete_artifacts, read_artifact, unique_temp_dir, validation_error_message, write_file,
};

#[test]
fn release_validator_rejects_missing_source_anchors() -> TestResult {
    let dir = unique_temp_dir("kle-missing-source-anchors")?;
    let paths = complete_artifacts(&dir)?;
    let leaf: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    let mut value = serde_json::to_value(leaf)?;
    value["canonical_binding"]
        .as_object_mut()
        .ok_or("canonical binding must be an object")?
        .remove("source_anchors");
    write_file(&paths.leaf_manifest, &value)?;
    let result = SourceClosureArtifactValidator::validate_for_mode(
        &paths,
        ArtifactValidationMode::KleRelease,
    );
    let message = validation_error_message(result, "missing source anchors must reject release")?;
    assert!(message.contains("missing field `source_anchors`"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}

#[test]
fn release_validator_rejects_uncaptured_source_anchors() -> TestResult {
    let dir = unique_temp_dir("kle-uncaptured-source-anchors")?;
    let paths = complete_artifacts(&dir)?;
    let result = SourceClosureArtifactValidator::validate_for_mode(
        &paths,
        ArtifactValidationMode::KleRelease,
    );
    let message = validation_error_message(result, "uncaptured anchors must reject release")?;
    assert!(message.contains("canonical binding source anchors were not captured"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
