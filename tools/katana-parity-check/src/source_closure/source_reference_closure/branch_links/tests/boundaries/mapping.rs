#![cfg(test)]

use super::super::fixture::{CANDIDATES, Case};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    generator,
    generic_interaction_mapping::{DeclaredEffectKind, reviewed_catalog::ReviewedMappingCatalog},
    materializer::SourceClosureMaterializer,
    operational_input::FIXED_KATANA_REVISION,
    operational_loader::SourceClosureInputLoaderVerifier,
    requirement_reference_catalog::semantic_membership::canonical::{
        ValidationContext, tests::OpenFixture,
    },
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
mod capture;
mod evidence;

pub(super) fn inspect(case: &Case<'_>) -> Result<ReviewedMappingCatalog, String> {
    inspect_source(&case.fixture.source, "branch-cut1-reviewed-partition")
}

fn inspect_source(
    source: &SourceClosureArtifact,
    purpose: &str,
) -> Result<ReviewedMappingCatalog, String> {
    let fixture = generator::operational_fixture(purpose).map_err(|error| error.to_string())?;
    let result = (|| {
        capture::complete(&fixture.input_json, &fixture.katana_root, source)?;
        let verified = SourceClosureInputLoaderVerifier::load(&fixture.input_json)?;
        assert_eq!(
            verified.input().root.katana_revision,
            source.root.katana_revision
        );
        SourceClosureMaterializer::inspect_reviewed_catalog(&verified, &fixture.katana_root)
    })();
    let cleanup = std::fs::remove_dir_all(&fixture.root).map_err(|error| error.to_string());
    let catalog = result?;
    cleanup?;
    Ok(catalog)
}

pub(super) fn require_same_candidates(case: &Case<'_>, catalog: &Value) -> Result<(), String> {
    require_candidate_table(case.fixture, catalog)
}

fn require_candidate_table(fixture: &OpenFixture, catalog: &Value) -> Result<(), String> {
    let rows = catalog["source_table"]
        .as_array()
        .ok_or("reviewed source table missing")?;
    let actual = rows
        .iter()
        .map(|row| {
            row["source_candidate_fingerprint"]
                .as_str()
                .ok_or("reviewed candidate identity missing")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut expected = fixture
        .binding
        .structured
        .candidates
        .iter()
        .map(|candidate| candidate.identity_fingerprint.as_str())
        .collect::<Vec<_>>();
    expected.sort_unstable();
    assert_eq!(actual, expected);
    assert_eq!(catalog["diagnostic_only"], true);
    assert_eq!(catalog["passing_claimed"], false);
    Ok(())
}

#[test]
fn full_reviewed_catalog_fixed_sdk_census() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let catalog = inspect_source(&fixture.source, "full-reviewed-catalog-census")?;
    let catalog = serde_json::to_value(catalog).map_err(|error| error.to_string())?;
    require_candidate_table(&fixture, &catalog)?;
    assert_eq!(catalog["katana_revision"], FIXED_KATANA_REVISION);
    assert_eq!(catalog["execution_performed"], false);
    let summary = census(&catalog)?;
    println!("reviewed_catalog_census={summary}");
    Ok(())
}

fn census(catalog: &Value) -> Result<Value, String> {
    let rows = catalog["source_table"]
        .as_array()
        .ok_or("missing source table")?;
    let mappings = catalog["mapping_fragment"]["mappings"]
        .as_array()
        .ok_or("missing reviewed mappings")?;
    let (reviewed, unmapped) = row_domains(rows)?;
    let effects = mapping_domains(mappings, &reviewed)?;
    let unreviewed = unmapped.values().sum::<usize>();
    assert_eq!(rows.len(), CANDIDATES);
    assert_eq!(catalog["source_candidate_count"], rows.len());
    assert_eq!(catalog["reviewed_count"], reviewed.len());
    assert_eq!(catalog["unreviewed_count"], unreviewed);
    assert_eq!(reviewed.len() + unreviewed, rows.len());
    Ok(json!({
        "katana_revision": catalog["katana_revision"],
        "source_candidates_fingerprint": catalog["source_candidates_fingerprint"],
        "source_candidate_count": rows.len(),
        "reviewed_count": reviewed.len(),
        "unreviewed_count": unreviewed,
        "diagnostic_only": catalog["diagnostic_only"],
        "execution_performed": catalog["execution_performed"],
        "passing_claimed": catalog["passing_claimed"],
        "reviewed_by_effect_kind": effects,
        "unmapped_by_requirement": unmapped,
    }))
}

type IdSet<'a> = BTreeSet<&'a str>;
type Counts<'a> = BTreeMap<&'a str, usize>;

fn row_domains(rows: &[Value]) -> Result<(IdSet<'_>, Counts<'_>), String> {
    let mut seen = BTreeSet::new();
    let mut reviewed = BTreeSet::new();
    let mut unmapped = BTreeMap::new();
    for row in rows {
        let id = text(row, "source_candidate_fingerprint")?;
        let requirement = text(row, "requirement_id")?;
        assert!(seen.insert(id), "duplicate source candidate {id}");
        match row["mapping_reviewed"].as_bool() {
            Some(true) => {
                reviewed.insert(id);
            }
            Some(false) => *unmapped.entry(requirement).or_insert(0) += 1,
            None => return Err(format!("missing reviewed flag for {id}")),
        }
    }
    Ok((reviewed, unmapped))
}

fn mapping_domains(mappings: &[Value], reviewed: &IdSet<'_>) -> Result<Counts<'static>, String> {
    let mut ids = BTreeSet::new();
    let mut counts = BTreeMap::new();
    for entry in mappings {
        let id = text(entry, "source_candidate_fingerprint")?;
        assert!(ids.insert(id), "duplicate reviewed mapping {id}");
        let kind = text(entry, "declared_effect_kind")?;
        let kind = DeclaredEffectKind::parse(kind).ok_or("unknown reviewed effect kind")?;
        *counts.entry(kind.as_str()).or_insert(0) += 1;
    }
    assert_eq!(&ids, reviewed);
    Ok(counts)
}

fn text<'a>(value: &'a Value, field: &str) -> Result<&'a str, String> {
    value[field]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| format!("missing or empty catalog field {field}"))
}
