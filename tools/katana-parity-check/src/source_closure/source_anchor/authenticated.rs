use std::collections::BTreeMap;

use super::super::{
    artifact_model::SourceClosureArtifact, fingerprint::sha256_hex, fixed_reference::SdkSourceRoot,
};
use super::{model::SourceAnchorCatalog, validation::verified_aliases};

pub(super) fn validate(
    catalog: &SourceAnchorCatalog,
    source: &SourceClosureArtifact,
    closure_bytes: &[u8],
    sdk: &SdkSourceRoot,
) -> Result<(), String> {
    let mut paths = BTreeMap::<String, ()>::new();
    for alias in verified_aliases(source)? {
        paths.insert(alias.source_path, ());
    }
    if catalog.source_closure_sha256 != sha256_hex(closure_bytes)
        || catalog.files.len() != paths.len()
    {
        return Err("catalog hashes or file set differ from authenticated closure inputs".into());
    }
    for path in paths.keys() {
        validate_file(catalog, source, sdk, path)?;
    }
    Ok(())
}

fn validate_file(
    catalog: &SourceAnchorCatalog,
    source: &SourceClosureArtifact,
    sdk: &SdkSourceRoot,
    path: &str,
) -> Result<(), String> {
    let bytes = sdk.read(path)?;
    let file = catalog
        .files
        .iter()
        .find(|file| file.path == path)
        .ok_or_else(|| format!("catalog omits alias-ledger path: {path}"))?;
    let closure_file = source
        .files
        .iter()
        .find(|file| file.path == path)
        .ok_or_else(|| format!("closure omits alias-ledger path: {path}"))?;
    if bytes != file.source_utf8.as_bytes()
        || sha256_hex(&bytes) != file.sha256
        || file.sha256 != closure_file.sha256
    {
        return Err(format!(
            "SDK-authenticated source differs from catalog or closure: {path}"
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "authenticated_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "cli_tests.rs"]
mod cli_tests;
