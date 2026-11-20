use super::{PreparedArtifacts, semantic};
use crate::source_closure::fixed_reference::SdkSourceRoot;

pub(super) fn for_write(
    prepared: &PreparedArtifacts,
    root: &std::path::Path,
    context: &semantic::ValidationContext,
) -> Result<semantic::ValidatedMembership, String> {
    let sdk = SdkSourceRoot::open(root)?;
    let source = prepared.source.publication_bytes()?;
    prepared.leaf.canonical_binding.validate_sdk_with_context(
        &prepared.source,
        &prepared.branches,
        &source,
        &sdk,
        context,
    )
}
