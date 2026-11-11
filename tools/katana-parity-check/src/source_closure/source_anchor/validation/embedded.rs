use super::super::{generation::scan_aliases, model::AnchoredFile, scan::scan_file};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact, fingerprint::sha256_hex,
    source_requirement_alias_ledger::AliasEntry,
};

pub(super) fn expected_anchored_file(
    source: &SourceClosureArtifact,
    files: &[AnchoredFile],
    path: &str,
    aliases: &[AliasEntry],
) -> Result<AnchoredFile, String> {
    let file = files
        .iter()
        .find(|file| file.path == path)
        .ok_or_else(|| format!("source anchor catalog is missing source file {path}"))?;
    validate_embedded_source(source, file, path)?;
    let source_bytes = file.source_utf8.as_bytes();
    let source_hash = sha256_hex(source_bytes);
    let text = std::str::from_utf8(source_bytes)
        .map_err(|error| format!("embedded source is not UTF-8 ({path}): {error}"))?;
    let syntax = syn::parse_file(text)
        .map_err(|error| format!("embedded source cannot be parsed ({path}): {error}"))?;
    let (_, mut unresolved) = scan_file(text, &syntax)?;
    let anchors = scan_aliases(text, &syntax, aliases)?;
    unresolved.sort();
    Ok(AnchoredFile {
        path: path.to_owned(),
        sha256: source_hash,
        source_utf8: text.to_owned(),
        anchors,
        unresolved_syntax: unresolved,
    })
}

fn validate_embedded_source(
    source: &SourceClosureArtifact,
    file: &AnchoredFile,
    path: &str,
) -> Result<(), String> {
    let source_hash = sha256_hex(file.source_utf8.as_bytes());
    if source_hash != file.sha256 {
        return Err(format!("embedded source bytes hash mismatch: {path}"));
    }
    let closure_file = source
        .files
        .iter()
        .find(|source_file| source_file.path == path)
        .ok_or_else(|| format!("source closure does not contain alias file: {path}"))?;
    if source_hash != closure_file.sha256 {
        return Err(format!(
            "embedded source differs from canonical source closure: {path}"
        ));
    }
    Ok(())
}
