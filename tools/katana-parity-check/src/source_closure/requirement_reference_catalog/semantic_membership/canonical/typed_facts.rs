use super::super::super::model::{Catalog, FileIdentity};
use super::{capture::CurrentSourceContext, identity};
use crate::source_closure::{
    operational_input::FIXED_KATANA_REVISION,
    source_anchor::typed_context::{self, TypedAnchor},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(super) enum ExternalAuthority {
    Unavailable,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum FactEvidence<T> {
    Captured { facts: Vec<T> },
    NotCaptured { reason: String },
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TypedIdentity {
    pub(super) origin: String,
    pub(super) fixed_revision: String,
    pub(super) path: String,
    pub(super) file_sha256: String,
    pub(super) row_identity: String,
    pub(super) occurrence_identity: String,
    pub(super) occurrence_ordinal: usize,
    pub(super) anchor: TypedAnchor,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TypedFacts {
    pub(super) anchor: FactEvidence<TypedIdentity>,
    pub(super) enum_variant: FactEvidence<TypedIdentity>,
    pub(super) construction: FactEvidence<TypedIdentity>,
    pub(super) test_declaration: FactEvidence<TypedIdentity>,
    pub(super) external_definition: FactEvidence<TypedIdentity>,
    pub(super) external_invocation: FactEvidence<TypedIdentity>,
}

pub(super) fn build(
    current: &CurrentSourceContext<'_>,
    refs: &Catalog,
    external: &ExternalAuthority,
) -> Result<TypedFacts, String> {
    let index = build_source_index(current)?;
    let collected = collect_row_facts(refs, &index)?;
    let (external_definition, external_invocation) = unavailable_external_facts(external);
    Ok(TypedFacts {
        anchor: FactEvidence::Captured {
            facts: collected.anchor,
        },
        enum_variant: FactEvidence::Captured {
            facts: collected.enum_variant,
        },
        construction: FactEvidence::Captured {
            facts: collected.construction,
        },
        test_declaration: FactEvidence::Captured {
            facts: collected.test_declaration,
        },
        external_definition,
        external_invocation,
    })
}

type SourceIndex<'a> = BTreeMap<&'a str, (&'a str, Vec<TypedAnchor>)>;

fn build_source_index<'a>(
    current: &'a CurrentSourceContext<'_>,
) -> Result<SourceIndex<'a>, String> {
    let sources = current.scopes.validated_source_bytes(
        current.source,
        current.source_bytes,
        current.branches,
    )?;
    let mut index = BTreeMap::new();
    for (path, hash, text) in sources {
        index.insert(path, (hash, typed_context::collect(text)?));
    }
    Ok(index)
}

fn collect_row_facts(refs: &Catalog, index: &SourceIndex<'_>) -> Result<CollectedFacts, String> {
    let mut collected = CollectedFacts::default();
    for row in &refs.rows {
        let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
        for occurrence in &row.occurrences {
            let mut files = occurrence.authenticated_files().peekable();
            if files.peek().is_none() {
                continue;
            }
            let occurrence_identity =
                identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?;
            for file in files {
                let facts = authenticated_facts(index, file)?;
                collected.append(
                    file,
                    &row_identity,
                    &occurrence_identity,
                    occurrence.ordinal,
                    facts,
                );
            }
        }
    }
    Ok(collected)
}

fn authenticated_facts<'a>(
    index: &'a SourceIndex<'_>,
    file: &FileIdentity,
) -> Result<&'a [TypedAnchor], String> {
    let (hash, facts) = index
        .get(file.path.as_str())
        .ok_or_else(|| format!("typed fact source missing: {}", file.path))?;
    if *hash != file.sha256 {
        return Err(format!("typed fact source SHA differs: {}", file.path));
    }
    Ok(facts)
}

fn unavailable_external_facts(
    external: &ExternalAuthority,
) -> (FactEvidence<TypedIdentity>, FactEvidence<TypedIdentity>) {
    let (external_definition, external_invocation) = match external {
        ExternalAuthority::Unavailable => (
            FactEvidence::NotCaptured {
                reason: "external_definition_authority_unavailable".into(),
            },
            FactEvidence::NotCaptured {
                reason: "external_invocation_authority_unavailable".into(),
            },
        ),
    };
    (external_definition, external_invocation)
}

#[derive(Default)]
struct CollectedFacts {
    anchor: Vec<TypedIdentity>,
    enum_variant: Vec<TypedIdentity>,
    construction: Vec<TypedIdentity>,
    test_declaration: Vec<TypedIdentity>,
}

impl CollectedFacts {
    fn append(
        &mut self,
        file: &FileIdentity,
        row_identity: &str,
        occurrence_identity: &str,
        occurrence_ordinal: usize,
        facts: &[TypedAnchor],
    ) {
        for fact in facts {
            let target = TypedIdentity {
                origin: "fixed_katana_workspace".into(),
                fixed_revision: FIXED_KATANA_REVISION.into(),
                path: file.path.clone(),
                file_sha256: file.sha256.clone(),
                row_identity: row_identity.into(),
                occurrence_identity: occurrence_identity.into(),
                occurrence_ordinal,
                anchor: fact.clone(),
            };
            match fact.kind.as_str() {
                "enum_variant" => self.enum_variant.push(target),
                "struct_construction" => self.construction.push(target),
                "test_declaration" => self.test_declaration.push(target),
                _ => self.anchor.push(target),
            }
        }
    }
}

#[cfg(test)]
#[path = "typed_facts_tests.rs"]
mod tests;
