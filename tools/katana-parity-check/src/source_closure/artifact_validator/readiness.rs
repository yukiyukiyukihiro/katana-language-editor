use super::{ArtifactValidationMode, LoadedArtifacts, sdk_authority, semantic};

pub(super) fn validate(
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
    context: &semantic::ValidationContext,
    errors: &mut Vec<String>,
) {
    let sdk = retain(
        "SDK authority",
        sdk_authority::validate(loaded, mode, context),
        errors,
    );
    let _embedded = retain(
        "canonical binding",
        sdk_authority::validate_canonical_binding(loaded, context),
        errors,
    );
    let binding = &loaded.leaf_manifest.canonical_binding;
    validate_projection(loaded, errors);
    if matches!(
        mode,
        ArtifactValidationMode::Full | ArtifactValidationMode::KleRelease
    ) {
        /* WHY: SDK認証失敗をembedded整合性の成功で救済しない。 */
        append_source_errors(loaded, sdk.flatten().as_ref(), errors);
    }
    if mode == ArtifactValidationMode::Full {
        errors.extend(semantic::completeness_errors(&binding.semantic_memberships));
    }
}

fn retain<T>(name: &str, result: Result<T, String>, errors: &mut Vec<String>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            errors.push(format!("leaf-manifest {name}: {error}"));
            None
        }
    }
}

fn append_source_errors(
    loaded: &LoadedArtifacts,
    validated: Option<&semantic::ValidatedMembership>,
    errors: &mut Vec<String>,
) {
    let Some(validated) = validated else {
        errors.push(missing_sdk_error(loaded));
        return;
    };
    match validated.source_completeness_errors(
        &loaded.source_closure_bytes,
        &loaded.branch_catalog,
        &loaded.leaf_manifest.canonical_binding,
    ) {
        Ok(residuals) => errors.extend(residuals),
        Err(error) => errors.push(format!("leaf-manifest validated source: {error}")),
    }
}

fn missing_sdk_error(loaded: &LoadedArtifacts) -> String {
    loaded
        .leaf_manifest
        .canonical_binding
        .source_completeness_failure("source completeness requires SDK-validated membership".into())
}

fn validate_projection(loaded: &LoadedArtifacts, errors: &mut Vec<String>) {
    let binding = &loaded.leaf_manifest.canonical_binding;
    if let Err(error) =
        binding.validate_projection(&loaded.branch_catalog, &loaded.leaf_manifest.leafs)
    {
        errors.push(format!("leaf-manifest projection: {error}"));
    }
}
