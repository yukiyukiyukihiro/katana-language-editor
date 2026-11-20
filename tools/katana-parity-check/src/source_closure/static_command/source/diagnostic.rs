use std::path::Path;

#[cfg(test)]
use serde_json::{Value, to_value};

use super::super::source::VerifiedSourceBytes;
#[cfg(test)]
use super::super::{population, registration};
use crate::source_closure::{
    fixed_reference::SdkSourceRoot, requirement_binding::RequirementBindingResult,
    source_action_binding::SourceActionBindingReport,
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

pub(super) fn draft(
    root: &Path,
    t2: &RequirementBindingResult,
    t3: &SourceActionBindingReport,
    structured: &StructuredLeafCandidatesReport,
    requirements: &[u8],
) -> Result<super::SourceSaveDraftV1, String> {
    let sdk = SdkSourceRoot::open(root)?;
    let bytes =
        VerifiedSourceBytes::load(|path| sdk.read(path)).map_err(|error| error.to_string())?;
    super::derive_file_save_source(&bytes, t2, t3, structured, requirements)
        .map(|verified| verified.0)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
pub(super) fn scanner_population(
    root: &Path,
    t3: &SourceActionBindingReport,
) -> Result<(Value, Value, String), String> {
    let sdk = SdkSourceRoot::open(root)?;
    let bytes =
        VerifiedSourceBytes::load(|path| sdk.read(path)).map_err(|error| error.to_string())?;
    let inventory = registration::derive(&bytes)?;
    let file = registration::file_commands(&inventory)?;
    let (routes, hash) =
        population::raw_routes(&bytes, file, t3).map_err(|error| error.to_string())?;
    Ok((
        to_value(file).map_err(|error| error.to_string())?,
        to_value(routes).map_err(|error| error.to_string())?,
        hash,
    ))
}
