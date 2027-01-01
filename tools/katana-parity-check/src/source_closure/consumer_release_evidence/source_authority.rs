use super::semantic;
use crate::source_closure::{fixed_reference::SdkSourceRoot, load::LoadedArtifacts};

pub(super) fn validate(
    loaded: &LoadedArtifacts,
    source: &[u8],
    context: &semantic::ValidationContext,
) -> Result<semantic::ValidatedMembership, String> {
    let sdk = SdkSourceRoot::open_default()?;
    let checked = loaded
        .leaf_manifest
        .canonical_binding
        .validate_sdk_with_context(
            &loaded.source_closure,
            &loaded.branch_catalog,
            source,
            &sdk,
            context,
        )
        .map_err(|error| format!("leaf-manifest canonical binding: {error}"))?;
    loaded.require_final_source(&checked)?;
    Ok(checked)
}
