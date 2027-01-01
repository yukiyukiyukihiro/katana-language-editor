use std::collections::BTreeSet;

use super::super::{
    model::{FileIdentity, Occurrence, SelectionOutcome, SemanticUnresolved},
    sources::{self, SourceIndex},
};
use crate::source_closure::{
    requirement_reference_occurrences::explicit_braced_file_paths,
    source_requirement_alias_ledger::AliasEntry,
};

pub(super) fn select_file_set(
    requirement_id: &str,
    occurrence: &mut Occurrence,
    aliases: &[AliasEntry],
    sources: &SourceIndex,
) {
    match resolve(requirement_id, &occurrence.content, aliases, sources) {
        Ok(files) => {
            occurrence.files = files;
            occurrence.selection = SelectionOutcome::FileSet;
            occurrence.unresolved = vec![SemanticUnresolved::ExecutionEffect];
        }
        Err(reason) => occurrence.unresolved = vec![reason],
    }
}

fn resolve(
    requirement_id: &str,
    query: &str,
    aliases: &[AliasEntry],
    sources: &SourceIndex,
) -> Result<Vec<FileIdentity>, SemanticUnresolved> {
    let paths = explicit_braced_file_paths(query)
        .or_else(|| expand(query))
        .ok_or(SemanticUnresolved::UnsupportedSyntax)?;
    paths
        .into_iter()
        .map(|query| {
            let path = sources::exact_path(requirement_id, &query, aliases, sources)?;
            Ok(FileIdentity {
                path: path.into(),
                sha256: sources[path].sha256.clone(),
            })
        })
        .collect()
}

fn expand(query: &str) -> Option<Vec<String>> {
    let (prefix, group) = query.split_once('{')?;
    let (members, suffix) = group.split_once('}')?;
    if !suffix.ends_with(".rs") || prefix.contains(['}', ',']) || suffix.contains(['{', '}', ',']) {
        return None;
    }
    let members = members.split(',').collect::<Vec<_>>();
    let unique = members.iter().copied().collect::<BTreeSet<_>>();
    if members.len() < 2
        || members.len() != unique.len()
        || members.iter().any(|member| !valid_member(member))
    {
        return None;
    }
    Some(
        members
            .into_iter()
            .map(|member| format!("{prefix}{member}{suffix}"))
            .collect(),
    )
}

fn valid_member(member: &str) -> bool {
    !member.is_empty()
        && member
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
}
