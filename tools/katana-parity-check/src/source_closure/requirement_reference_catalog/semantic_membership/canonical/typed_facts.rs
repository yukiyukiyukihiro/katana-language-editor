use super::super::super::model::{Catalog, FileIdentity};
use super::{
    admission_witness::{CaptureWitnessEvidence, reviewed_ui_inventory},
    capture::CurrentSourceContext,
    external_facts::{self, ExternalSourceWitness},
    identity, reviewed_breadcrumb_source, reviewed_document_navigation,
    reviewed_source_ranges::ReviewedRange,
    reviewed_status_source, reviewed_toc_source, search_routes,
};
use crate::source_closure::{
    operational_input::FIXED_KATANA_REVISION,
    source_anchor::typed_context::{self, TypedAnchor},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub(super) enum FactEvidence<T> {
    Captured { facts: Vec<T> },
    NotCaptured { reason: String },
}
impl<T> FactEvidence<T> {
    fn captured(facts: Vec<T>) -> Self {
        Self::Captured { facts }
    }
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
    pub(super) dirty_status_source: Vec<ReviewedRange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) activity_status_source: Vec<ReviewedRange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) toc_scroll_source: Vec<ReviewedRange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) breadcrumb_source: Vec<ReviewedRange>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) document_navigation_source: Vec<ReviewedRange>,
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
    let reviewed_ui = reviewed_ui_inventory(witness);
    Ok(TypedFacts {
        anchor: FactEvidence::captured(collected.anchor),
        enum_variant: FactEvidence::captured(collected.enum_variant),
        construction: FactEvidence::captured(collected.construction),
        test_declaration: FactEvidence::captured(collected.test_declaration),
        external_definition,
        external_invocation,
        search_routes: search_routes::capture(refs, current.branches, &sources, witness)?,
        activity_status_source: reviewed_status_source::capture_activity(
            witness,
            reviewed_ui.is_some(),
        ),
        replace_route_source_tree_sha256: reviewed_ui,
        dirty_status_source: reviewed_status_source::capture_dirty(witness),
        toc_scroll_source: reviewed_toc_source::capture(witness),
        breadcrumb_source: reviewed_breadcrumb_source::capture(witness),
        document_navigation_source: reviewed_document_navigation::capture(witness),
    })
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
