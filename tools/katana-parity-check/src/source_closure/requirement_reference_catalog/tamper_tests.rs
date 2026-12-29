use super::{
    super::{generation, model::Catalog},
    sdk_fixture::Fixture,
};
use crate::source_closure::{fingerprint::sha256_hex, source_anchor::model::SourceAnchorCatalog};

#[path = "tamper_support.rs"]
mod support;

const SELECTED_CACHE_OPERATIONS: usize = 8;
const REMOVE_CANDIDATE: usize = 3;
const DUPLICATE_CANDIDATE: usize = 4;
const SWAP_CANDIDATES: usize = 5;
const REPLACE_CANDIDATE: usize = 6;

#[test]
fn reconstruction_rejects_missing_duplicate_swapped_and_selected_cache_records()
-> Result<(), String> {
    let fixture = Fixture::load()?;
    reject_basic_row_shapes(&fixture)?;
    reject_selected_cache_mutations(&fixture)?;
    reject_rehashed_context_mutation(&fixture)
}

#[test]
fn forged_source_with_recomputed_file_closure_anchor_and_catalog_hashes_is_rejected()
-> Result<(), String> {
    let fixture = Fixture::load()?;
    let (value, closure, closure_bytes, path, hash) = support::rewrite_anchor_source(&fixture)?;
    let (anchors, anchor_bytes) = support::rebuild_anchor_catalog(value, &closure, &closure_bytes)?;
    let mut catalog = fixture.catalog.clone();
    catalog.source_closure_sha256 = sha256_hex(&closure_bytes);
    catalog.source_anchor_sha256 = sha256_hex(&anchor_bytes);
    support::refresh_catalog_file_hashes(&mut catalog, &path, &hash);
    support::assert_forged_catalog_rejected(
        &fixture,
        &closure,
        &closure_bytes,
        &anchors,
        &anchor_bytes,
        &catalog,
    )
}
fn reject(fixture: &Fixture, catalog: &Catalog) -> Result<(), String> {
    assert!(fixture.validate(&generation::canonical(catalog)?).is_err());
    Ok(())
}

fn reject_basic_row_shapes(fixture: &Fixture) -> Result<(), String> {
    let mut missing = fixture.catalog.clone();
    missing.rows.pop();
    reject(fixture, &missing)?;
    let mut duplicate = fixture.catalog.clone();
    duplicate.rows.push(duplicate.rows[0].clone());
    reject(fixture, &duplicate)?;
    let mut swapped = fixture.catalog.clone();
    swapped.rows.swap(0, 1);
    reject(fixture, &swapped)
}

fn reject_selected_cache_mutations(fixture: &Fixture) -> Result<(), String> {
    let original = &fixture.catalog;
    let row_index = original
        .rows
        .iter()
        .position(|row| row.requirement_id == "replace.current")
        .ok_or("missing replacement row")?;
    for operation in 0..SELECTED_CACHE_OPERATIONS {
        let mut catalog = original.clone();
        mutate_selected_cache_record(&mut catalog.rows[row_index], operation)?;
        reject(fixture, &catalog)?;
    }
    Ok(())
}

fn mutate_selected_cache_record(
    row: &mut super::super::model::RequirementRow,
    operation: usize,
) -> Result<(), String> {
    match operation {
        0 => {
            row.occurrences.pop();
        }
        1 => row.occurrences.push(row.occurrences[0].clone()),
        2 => row.occurrences.swap(0, 1),
        _ => mutate_selected_candidate(row, operation)?,
    }
    Ok(())
}

fn mutate_selected_candidate(
    row: &mut super::super::model::RequirementRow,
    operation: usize,
) -> Result<(), String> {
    let item = row
        .occurrences
        .iter_mut()
        .find(|item| item.candidates.len() == 2)
        .ok_or("no ambiguous declaration")?;
    match operation {
        REMOVE_CANDIDATE => {
            item.candidates.pop();
        }
        DUPLICATE_CANDIDATE => item.candidates.push(item.candidates[0].clone()),
        SWAP_CANDIDATES => item.candidates.swap(0, 1),
        REPLACE_CANDIDATE => item.candidates[0] = item.candidates[1].clone(),
        _ => item.candidates[0].span.start += 1,
    }
    Ok(())
}

fn reject_rehashed_context_mutation(fixture: &Fixture) -> Result<(), String> {
    let mut rehashed = fixture.catalog.clone();
    let candidate = rehashed
        .rows
        .iter_mut()
        .flat_map(|row| &mut row.occurrences)
        .flat_map(|item| &mut item.candidates)
        .find(|item| item.impl_context.is_some())
        .ok_or("missing impl")?;
    let context = candidate.impl_context.as_mut().ok_or("missing context")?;
    context.self_type.raw = "AnotherType<T>".into();
    context.self_type.sha256 = sha256_hex(context.self_type.raw.as_bytes());
    context.evidence.sha256 = sha256_hex(context.evidence.raw.as_bytes());
    reject(fixture, &rehashed)
}
