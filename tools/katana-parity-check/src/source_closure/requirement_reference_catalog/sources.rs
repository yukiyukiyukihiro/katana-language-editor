use std::collections::BTreeMap;

use super::{
    declarations,
    model::{Candidate, SemanticUnresolved},
};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact, fingerprint::sha256_hex, fixed_reference::SdkSourceRoot,
    source_requirement_alias_ledger::AliasEntry,
    source_requirements_ledger::SourceRequirementsLedger,
};

pub(super) struct AuthenticatedFile {
    pub(super) sha256: String,
    pub(super) declarations: Vec<Candidate>,
    pub(super) source_utf8: String,
}

pub(super) type SourceIndex = BTreeMap<String, AuthenticatedFile>;

pub(super) fn load(
    closure: &SourceClosureArtifact,
    sdk: &SdkSourceRoot,
) -> Result<SourceIndex, String> {
    let mut index = SourceIndex::new();
    for file in &closure.files {
        if index.contains_key(&file.path) {
            return Err(format!("duplicate canonical file: {}", file.path));
        }
        let bytes = sdk.read(&file.path)?;
        index.insert(
            file.path.clone(),
            authenticate(&file.path, &bytes, &file.sha256)?,
        );
    }
    Ok(index)
}

pub(super) fn authenticate(
    path: &str,
    bytes: &[u8],
    expected_sha256: &str,
) -> Result<AuthenticatedFile, String> {
    let sha256 = sha256_hex(bytes);
    if sha256 != expected_sha256 {
        return Err(format!("SDK source differs from canonical closure: {path}"));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|error| format!("SDK source is not UTF-8 ({path}): {error}"))?;
    let declarations = declarations::collect(path, text, &sha256)?;
    Ok(AuthenticatedFile {
        sha256,
        declarations,
        source_utf8: text.into(),
    })
}

pub(super) fn exact_path<'a>(
    requirement_id: &str,
    query: &str,
    aliases: &'a [AliasEntry],
    sources: &'a SourceIndex,
) -> Result<&'a str, SemanticUnresolved> {
    if query.contains(['{', '}', ',', '\\'])
        || query
            .split('/')
            .any(|segment| matches!(segment, "" | "." | ".."))
    {
        return Err(SemanticUnresolved::PathNotAuthenticated);
    }
    if let Some((path, _)) = sources.get_key_value(query) {
        return Ok(path);
    }
    if query.contains('/') {
        let normalized = SourceRequirementsLedger::normalize_editor_requirement_source(query)
            .ok_or(SemanticUnresolved::PathNotAuthenticated)?;
        return sources
            .get_key_value(&normalized)
            .map(|(path, _)| path.as_str())
            .ok_or(SemanticUnresolved::PathNotAuthenticated);
    }
    let matching = aliases
        .iter()
        .filter(|alias| alias.requirement_id == requirement_id && alias.short_reference == query)
        .collect::<Vec<_>>();
    match matching.as_slice() {
        [alias] if sources.contains_key(&alias.source_path) => Ok(&alias.source_path),
        [] => Err(SemanticUnresolved::PathNotAuthenticated),
        _ => Err(SemanticUnresolved::AmbiguousPath),
    }
}

pub(super) fn from_validated_bytes<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a str, &'a str)>,
) -> Result<SourceIndex, String> {
    let mut index = SourceIndex::new();
    for (path, sha256, source) in files {
        if index
            .insert(path.into(), authenticate(path, source.as_bytes(), sha256)?)
            .is_some()
        {
            return Err(format!("duplicate validated scope source: {path}"));
        }
    }
    Ok(index)
}
