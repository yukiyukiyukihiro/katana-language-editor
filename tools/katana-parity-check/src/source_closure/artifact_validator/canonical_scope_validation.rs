use super::{ArtifactValidationMode, LoadedArtifacts};
use crate::source_closure::fixed_reference::SdkSourceRoot;

pub(super) fn validate(
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
    errors: &mut Vec<String>,
) {
    if let Err(error) = validate_source_evidence(loaded, mode) {
        errors.push(error);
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

fn validate_source_evidence(
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
) -> Result<(), String> {
    let binding = &loaded.leaf_manifest.canonical_binding;
    let source = &loaded.source_closure;
    let bytes = &loaded.source_closure_bytes;
    let authenticate = mode != ArtifactValidationMode::Rc
        && (binding.branch_scopes.is_captured() || binding.source_anchors.is_captured());
    let sdk = authenticate
        .then(SdkSourceRoot::open_default)
        .transpose()
        .map_err(|error| format!("fixed SDK source authority unavailable: {error}"))?;
    let scopes = &binding.branch_scopes;
    let anchors = &binding.source_anchors;
    match &sdk {
        Some(sdk) if scopes.is_captured() => {
            scopes.validate_sdk_authenticated(source, bytes, &loaded.branch_catalog, sdk)
        }
        _ => scopes.validate(source, bytes, &loaded.branch_catalog),
    }
    .map_err(|error| format!("leaf-manifest branch scopes: {error}"))?;
    match &sdk {
        Some(sdk) if anchors.is_captured() => {
            anchors.validate_sdk_authenticated(source, bytes, sdk)
        }
        _ => anchors.validate(source, bytes),
    }
    .map_err(|error| format!("leaf-manifest source anchors: {error}"))
}
