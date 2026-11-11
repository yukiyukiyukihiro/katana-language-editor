use super::super::super::model::{Catalog, FileIdentity};
use super::{
    admission_witness::CaptureWitnessEvidence,
    capture::CurrentSourceContext,
    external_facts::{self, ExternalSourceWitness},
    identity, reviewed_dirty_status, search_routes,
};
use crate::source_closure::{
    operational_input::FIXED_KATANA_REVISION,
    source_anchor::typed_context::{self, TypedAnchor},
    user_mandated_replace_route::{REVIEWED_TREE_SHA256, inventory_sha256},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) search_routes: Vec<search_routes::SearchRouteFact>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) replace_route_source_tree_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) dirty_status_source: Vec<reviewed_dirty_status::ReviewedRange>,
}

pub(super) fn build(
    current: &CurrentSourceContext<'_>,
    refs: &Catalog,
    witness: &CaptureWitnessEvidence,
    external: Option<&ExternalSourceWitness>,
) -> Result<TypedFacts, String> {
    let sources = current.scopes.validated_source_bytes(
        current.source,
        current.source_bytes,
        current.branches,
    )?;
    let collected = collect_row_facts(refs, &build_source_index(&sources)?)?
        .with_tab_constructions(external_facts::tab_filter_constructions(refs, external)?);
    let external_definition = external_facts::definitions(refs, witness, external)?;
    let external_invocation = external_facts::invocations(refs, &external_definition, &sources)?;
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
        search_routes: search_routes::capture(refs, current.branches, &sources, witness)?,
        replace_route_source_tree_sha256: reviewed_replace_inventory(witness),
        dirty_status_source: reviewed_dirty_status::capture(witness),
    })
}

pub(super) fn reviewed_replace_inventory(witness: &CaptureWitnessEvidence) -> Option<String> {
    let CaptureWitnessEvidence::Captured { witness } = witness else {
        return None;
    };
    let hash = inventory_sha256(
        witness
            .input
            .root
            .evidence
            .katana_tree
            .iter()
            .map(|file| (file.source_path.as_str(), file.evidence.sha256.as_str())),
    );
    (hash == REVIEWED_TREE_SHA256).then_some(hash)
}

type SourceIndex<'a> = BTreeMap<&'a str, (&'a str, Vec<TypedAnchor>)>;

fn build_source_index<'a>(
    sources: &[(&'a str, &'a str, &'a str)],
) -> Result<SourceIndex<'a>, String> {
    let mut index = BTreeMap::new();
    for &(path, hash, text) in sources {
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

#[derive(Default)]
struct CollectedFacts {
    anchor: Vec<TypedIdentity>,
    enum_variant: Vec<TypedIdentity>,
    construction: Vec<TypedIdentity>,
    test_declaration: Vec<TypedIdentity>,
}

impl CollectedFacts {
    fn with_tab_constructions(mut self, constructions: Vec<TypedIdentity>) -> Self {
        self.construction.extend(constructions);
        self
    }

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
