use super::{ArtifactValidationMode, LoadedArtifacts};
use crate::source_closure::fixed_reference::SdkSourceRoot;
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::ValidationContext;

pub(super) fn validate_canonical_binding(
    loaded: &LoadedArtifacts,
    context: &ValidationContext,
) -> Result<(), String> {
    loaded
        .leaf_manifest
        .canonical_binding
        .validate_with_context(
            &loaded.source_closure,
            &loaded.branch_catalog,
            &loaded.source_closure_bytes,
            context,
        )
        .map(|_| ())
}

pub(super) fn validate(
    loaded: &LoadedArtifacts,
    mode: ArtifactValidationMode,
    context: &ValidationContext,
) -> Result<(), String> {
    let binding = &loaded.leaf_manifest.canonical_binding;
    if !matches!(
        mode,
        ArtifactValidationMode::KleRelease | ArtifactValidationMode::Full
    ) {
        return Ok(());
    }
    binding.check_revision()?;
    let sdk = SdkSourceRoot::open_default()
        .map_err(|error| format!("fixed SDK source authority unavailable: {error}"))?;
    binding
        .validate_sdk_with_context(
            &loaded.source_closure,
            &loaded.branch_catalog,
            &loaded.source_closure_bytes,
            &sdk,
            context,
        )
        .map(|_| ())
}
