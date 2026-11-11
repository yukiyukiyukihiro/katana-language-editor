use std::fs;

use super::{generation, model::Catalog};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact, fixed_reference::SdkSourceRoot,
    operational_cli::CliOptions, source_anchor::model::SourceAnchorCatalog,
};

pub(super) fn validate(options: &CliOptions) -> Result<(), String> {
    let sdk = generation::sdk(options)?;
    let bytes = fs::read(options.one("catalog")?)
        .map_err(|error| format!("read requirement reference catalog: {error}"))?;
    let (closure, closure_bytes, anchors, anchor_bytes) = generation::inputs(options)?;
    validate_bytes(
        &bytes,
        &closure,
        &closure_bytes,
        &anchor_bytes,
        &anchors,
        &sdk,
    )
}

pub(super) fn validate_bytes(
    bytes: &[u8],
    closure: &SourceClosureArtifact,
    closure_bytes: &[u8],
    anchor_bytes: &[u8],
    anchors: &SourceAnchorCatalog,
    sdk: &SdkSourceRoot,
) -> Result<(), String> {
    let submitted: Catalog = serde_json::from_slice(bytes)
        .map_err(|error| format!("invalid requirement reference catalog: {error}"))?;
    if generation::canonical(&submitted)? != bytes {
        return Err("requirement reference catalog is not canonical JSON".into());
    }
    let expected = generation::build(closure, closure_bytes, anchor_bytes, anchors, sdk)?;
    if generation::canonical(&expected)? != bytes {
        return Err("catalog differs from independently reconstructed requirement occurrences and declarations".into());
    }
    Ok(())
}
