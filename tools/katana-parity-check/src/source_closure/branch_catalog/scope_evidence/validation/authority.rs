use serde::Serialize;
use std::collections::BTreeSet;

use super::super::model::{SCHEMA, ScopeCatalog};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    fingerprint::sha256_hex,
    model::CANONICAL_PROFILE_IDS,
    operational_input::FIXED_KATANA_REVISION,
};

pub(super) fn validate(
    catalog: &ScopeCatalog,
    source: &SourceClosureArtifact,
    source_bytes: &[u8],
    branches: &BranchCatalogArtifact,
) -> Result<(), String> {
    if catalog.schema != SCHEMA || source.root.katana_revision != FIXED_KATANA_REVISION {
        return Err("branch scope catalog schema/revision mismatch".into());
    }
    let profile_ids = source
        .profiles
        .iter()
        .map(|profile| profile.id.as_str())
        .collect::<BTreeSet<_>>();
    if profile_ids != CANONICAL_PROFILE_IDS.into_iter().collect()
        || profile_ids.len() != source.profiles.len()
    {
        return Err("branch scope canonical source requires exactly all three profiles".into());
    }
    let decoded: SourceClosureArtifact = serde_json::from_slice(source_bytes)
        .map_err(|error| format!("branch scope canonical source bytes are invalid: {error}"))?;
    if !same(&decoded, source)?
        || catalog.source_closure_sha256 != sha256_hex(source_bytes)
        || !same(&catalog.root, &source.root)?
        || !same(&branches.root, &source.root)?
    {
        return Err("branch scope catalog source bytes/root mismatch".into());
    }
    Ok(())
}

fn same<T: Serialize>(left: &T, right: &T) -> Result<bool, String> {
    let left = serde_json::to_value(left).map_err(|error| error.to_string())?;
    let right = serde_json::to_value(right).map_err(|error| error.to_string())?;
    Ok(left == right)
}
