use super::{ArtifactValidationMode, LoadedArtifacts};
use crate::source_closure::fixed_reference::SdkSourceRoot;

pub(super) fn validate(
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
    errors: &mut Vec<String>,
) {
    if let Err(error) = validate_branch_scopes(loaded, mode) {
        errors.push(format!("leaf-manifest branch scopes: {error}"));
    }
    if let Err(error) = loaded
        .leaf_manifest
        .canonical_binding
        .validate(&loaded.source_closure, &loaded.branch_catalog)
    {
        errors.push(format!("leaf-manifest canonical binding: {error}"));
    }
    if let Err(error) = loaded
        .leaf_manifest
        .canonical_binding
        .validate_projection(&loaded.branch_catalog, &loaded.leaf_manifest.leafs)
    {
        errors.push(format!("leaf-manifest projection: {error}"));
    }
    if mode != ArtifactValidationMode::Rc {
        errors.extend(
            loaded
                .leaf_manifest
                .canonical_binding
                .release_completeness_errors(),
        );
    }
}

fn validate_branch_scopes(
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
) -> Result<(), String> {
    let scopes = &loaded.leaf_manifest.canonical_binding.branch_scopes;
    if scopes.is_captured() && mode != ArtifactValidationMode::Rc {
        let sdk = SdkSourceRoot::open_default()
            .map_err(|error| format!("fixed SDK source authority unavailable: {error}"))?;
        scopes.validate_sdk_authenticated(
            &loaded.source_closure,
            &loaded.source_closure_bytes,
            &loaded.branch_catalog,
            &sdk,
        )
    } else {
        scopes.validate(
            &loaded.source_closure,
            &loaded.source_closure_bytes,
            &loaded.branch_catalog,
        )
    }
}
