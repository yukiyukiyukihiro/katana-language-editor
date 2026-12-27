#[test]
fn parity_entrypoint_uses_only_source_closure_for_leaf_acceptance() -> Result<(), String> {
    let source = include_str!("main.rs");
    let declared_modules = declared_modules(source)?;
    assert!(source.contains("LeafCapabilityAudit::validate(&repo_root, mode)"));
    assert!(source.contains("LeafCapabilityAudit::validate_host_e2e_execution"));
    assert!(source.contains("if mode == ArtifactValidationMode::Full"));
    assert!(!source.contains(&["FEAT", "URES"].concat()));
    assert!(!source.contains(&["CapabilityManifest", "Audit"].concat()));
    assert!(!source.contains(&["LegacyLeafCapability", "Audit"].concat()));
    assert!(!source.contains(&["for ", "feature in"].concat()));
    assert!(!source.contains(&["validate_", "feature("].concat()));
    assert!(source.contains("ReleaseGateAudit::validate()"));
    assert!(
        declared_modules
            .iter()
            .any(|declared| declared == "release_gate")
    );
    assert!(
        declared_modules
            .iter()
            .any(|declared| declared == "source_closure")
    );
    Ok(())
}

fn declared_modules(source: &str) -> Result<Vec<String>, String> {
    let file = syn::parse_file(source)
        .map_err(|error| format!("main.rs must remain valid Rust: {error}"))?;
    Ok(file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Mod(module) => Some(module.ident.to_string()),
            _ => None,
        })
        .collect())
}

#[test]
fn parity_entrypoint_rejects_unknown_validation_modes() {
    let arguments = ["--mode".to_string(), "skip".to_string()];
    let result = super::parse_validation_mode(&arguments);
    assert!(matches!(result, Err(message) if message.contains("usage:")));
}

#[test]
fn parity_entrypoint_defaults_to_kle_release_and_keeps_downstream_aliases() {
    assert_eq!(
        super::parse_validation_mode(&[]),
        Ok(super::ArtifactValidationMode::KleRelease)
    );
    assert_eq!(
        super::parse_validation_mode(&["--mode".to_string(), "downstream-full".to_string()]),
        Ok(super::ArtifactValidationMode::Full)
    );
    assert_eq!(
        super::parse_validation_mode(&["--mode".to_string(), "full".to_string()]),
        Ok(super::ArtifactValidationMode::Full)
    );
}
