use super::{
    Catalog, FileIdentity, RequirementRow, TypedIdentity, occurrence_identity,
    referenced_call_source,
};
use crate::source_closure::operational_input::FIXED_KATANA_REVISION;
use std::collections::BTreeSet;

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct InvocationScope {
    row: String,
    occurrence: String,
    ordinal: usize,
    path: String,
    sha256: String,
    symbol: String,
}

impl InvocationScope {
    fn expected(
        row: &str,
        occurrence: String,
        ordinal: usize,
        file: &FileIdentity,
        symbol: &str,
    ) -> Self {
        Self {
            row: row.into(),
            occurrence,
            ordinal,
            path: file.path.clone(),
            sha256: file.sha256.clone(),
            symbol: symbol.into(),
        }
    }

    fn captured(fact: &TypedIdentity) -> Option<Self> {
        if fact.origin != "fixed_katana_workspace"
            || fact.fixed_revision != FIXED_KATANA_REVISION
            || fact.anchor.relation != "external_invocation_candidate"
            || fact.anchor.kind != "qualified_call"
        {
            return None;
        }
        Some(Self {
            row: fact.row_identity.clone(),
            occurrence: fact.occurrence_identity.clone(),
            ordinal: fact.occurrence_ordinal,
            path: fact.path.clone(),
            sha256: fact.file_sha256.clone(),
            symbol: fact.anchor.name.clone(),
        })
    }
}

pub(in crate::source_closure::requirement_reference_catalog::semantic_membership::canonical) fn scopes_match(
    references: &Catalog,
    definitions: &[TypedIdentity],
    invocations: &[TypedIdentity],
) -> Result<bool, String> {
    let expected = expected_scopes(references, definitions)?;
    let observed = invocations
        .iter()
        .map(InvocationScope::captured)
        .collect::<Option<BTreeSet<_>>>();
    Ok(!expected.is_empty() && observed.as_ref() == Some(&expected))
}

fn expected_scopes(
    references: &Catalog,
    definitions: &[TypedIdentity],
) -> Result<BTreeSet<InvocationScope>, String> {
    let definition_occurrences = definitions
        .iter()
        .map(|fact| {
            (
                fact.row_identity.as_str(),
                fact.occurrence_identity.as_str(),
                fact.occurrence_ordinal,
            )
        })
        .collect::<BTreeSet<_>>();
    let mut expected = BTreeSet::new();
    for row in &references.rows {
        append_row_scopes(row, &definition_occurrences, &mut expected)?;
    }
    Ok(expected)
}

type DefinitionOccurrences<'a> = BTreeSet<(&'a str, &'a str, usize)>;

fn append_row_scopes(
    row: &RequirementRow,
    definitions: &DefinitionOccurrences<'_>,
    expected: &mut BTreeSet<InvocationScope>,
) -> Result<(), String> {
    let row_id = super::identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    for occurrence in &row.occurrences {
        let Some((symbol, file)) = referenced_call_source(row, occurrence) else {
            continue;
        };
        let occurrence_id = occurrence_identity(occurrence)?;
        if definitions.contains(&(row_id.as_str(), occurrence_id.as_str(), occurrence.ordinal)) {
            expected.insert(InvocationScope::expected(
                &row_id,
                occurrence_id,
                occurrence.ordinal,
                &file,
                symbol,
            ));
        }
    }
    Ok(())
}
