use super::*;

#[test]
fn production_validator_rejects_forged_omission_from_source_derived_leaf_profiles() -> TestResult {
    let dir = unique_temp_dir("katana-parity-source-closure-leaf-profile-omission")?;
    let paths = complete_artifacts(&dir)?;
    let mut leaf_root: LeafManifestArtifact = read_artifact(&paths.leaf_manifest)?;
    leaf_root.leafs[0]
        .required_profile_ids
        .retain(|profile_id| profile_id != "windows-latest");
    write_file(&paths.leaf_manifest, &leaf_root)?;

    assert_eq!(leaf_root.leafs[0].required_profile_ids.len(), 2);
    let result =
        SourceClosureArtifactValidator::validate_for_mode(&paths, ArtifactValidationMode::Rc);
    let message = validation_error_message(result, "expected omitted leaf profile rejection")?;
    assert!(message.contains("required profiles do not match source branch/action partitions"));
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
