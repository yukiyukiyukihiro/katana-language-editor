use super::{ImmutableMappingInputs, semantic};
use crate::source_closure::{
    fixed_reference::SdkSourceRoot, source_reference_closure::canonical_bytes,
};

pub(super) fn validate(
    inputs: &ImmutableMappingInputs,
    source: &[u8],
    context: &semantic::ValidationContext,
) -> Result<semantic::ValidatedMembership, String> {
    let sdk = SdkSourceRoot::open_default()?;
    let checked = inputs
        .manifest
        .canonical_binding
        .validate_sdk_with_context(&inputs.source, &inputs.branches, source, &sdk, context)?;
    let branch_bytes = canonical_bytes(&inputs.branches).map_err(|e| e.to_string())?;
    let leaf_bytes = canonical_bytes(&inputs.manifest).map_err(|e| e.to_string())?;
    let reference = checked.source_reference()?;
    reference.require_sdk()?;
    reference
        .bind_final_leaf(source, &branch_bytes, &leaf_bytes)?
        .require_sdk()?;
    Ok(checked)
}
