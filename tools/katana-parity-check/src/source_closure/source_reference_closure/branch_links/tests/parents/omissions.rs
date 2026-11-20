#![cfg(test)]

use super::super::{
    assertions,
    fixture::{self, Case},
    oracle,
};
use crate::source_closure::{branch_catalog::BranchScopeEvidence, fingerprint::sha256_hex};

const PATH: &str = "crates/katana-ui/src/app/action/file_open.rs";

pub(super) fn omissions(case: &Case<'_>) -> Result<(), String> {
    missing_site(case)?;
    missing_file(case)
}

fn missing_site(case: &Case<'_>) -> Result<(), String> {
    fixture::baseline(case)?;
    let id = &case.reference.branch_links.rows[fixture::execution(case)?].branch_id;
    let mut scope = serde_json::to_value(&case.fixture.binding.branch_scopes)
        .map_err(|error| error.to_string())?;
    let sites = scope
        .pointer_mut("/captured/catalog/branches")
        .and_then(serde_json::Value::as_array_mut)
        .ok_or("missing scope sites")?;
    let before = sites.len();
    sites.retain(|row| row["branch_id"].as_str() != Some(id));
    assert_eq!(sites.len() + 1, before);
    let mut branches = case.fixture.branches.clone();
    let before = branches.branches.len();
    branches.branches.retain(|branch| branch.branch_id != *id);
    assert_eq!(branches.branches.len() + 1, before);
    let scope: BranchScopeEvidence =
        serde_json::from_value(scope).map_err(|error| error.to_string())?;
    assertions::error(
        scope.validate(&case.fixture.source, &case.fixture.source_bytes, &branches),
        "omits or invents authenticated AST sites",
    )
}

fn missing_file(case: &Case<'_>) -> Result<(), String> {
    fixture::baseline(case)?;
    let mut source = case.fixture.source.clone();
    let before = source.files.len();
    source.files.retain(|file| file.path != PATH);
    assert_eq!(source.files.len() + 1, before);
    let bytes = source.publication_bytes()?;
    let mut binding = case.fixture.binding.clone();
    omit_scope_file(&mut binding, &bytes)?;
    assert_ne!(
        oracle::encode(&binding)?,
        oracle::encode(&case.fixture.binding)?
    );
    assertions::error(
        binding.validate_sdk_with_context(
            &source,
            &case.fixture.branches,
            &bytes,
            &super::sdk()?,
            case.context,
        ),
        "catalog hashes or file set differ from authenticated closure inputs",
    )
}

fn omit_scope_file(
    binding: &mut crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence,
    bytes: &[u8],
) -> Result<(), String> {
    let mut scope =
        serde_json::to_value(&binding.branch_scopes).map_err(|error| error.to_string())?;
    let files = scope
        .pointer_mut("/captured/catalog/files")
        .and_then(serde_json::Value::as_array_mut)
        .ok_or("missing scope files")?;
    let before = files.len();
    files.retain(|file| file["path"] != PATH);
    assert_eq!(files.len() + 1, before);
    scope["captured"]["catalog"]["source_closure_sha256"] = sha256_hex(bytes).into();
    binding.branch_scopes = serde_json::from_value(scope).map_err(|error| error.to_string())?;
    Ok(())
}
