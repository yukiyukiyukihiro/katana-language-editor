use super::{
    super::{generation, model::Catalog},
    sdk_fixture::Fixture,
};
use crate::source_closure::{fingerprint::sha256_hex, source_anchor::model::SourceAnchorCatalog};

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
    let (value, closure, closure_bytes, path, hash) = rewrite_anchor_source(&fixture)?;
    let (anchors, anchor_bytes) = rebuild_anchor_catalog(value, &closure, &closure_bytes)?;
    let mut catalog = fixture.catalog.clone();
    catalog.source_closure_sha256 = sha256_hex(&closure_bytes);
    catalog.source_anchor_sha256 = sha256_hex(&anchor_bytes);
    refresh_catalog_file_hashes(&mut catalog, &path, &hash);
    assert_forged_catalog_rejected(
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

type ForgedAnchorInputs = (
    serde_json::Value,
    crate::source_closure::artifact_model::SourceClosureArtifact,
    Vec<u8>,
    String,
    String,
);

fn rewrite_anchor_source(fixture: &Fixture) -> Result<ForgedAnchorInputs, String> {
    let mut closure = fixture.closure.clone();
    let mut value = serde_json::to_value(&fixture.anchors).map_err(|error| error.to_string())?;
    let file = value["files"][0]
        .as_object_mut()
        .ok_or("missing anchor file")?;
    let path = file["path"].as_str().ok_or("missing path")?.to_string();
    let text = format!(
        "{}\n// forged source\n",
        file["source_utf8"].as_str().ok_or("missing source")?
    );
    let hash = sha256_hex(text.as_bytes());
    file.insert("source_utf8".into(), text.into());
    file.insert("sha256".into(), hash.clone().into());
    closure
        .files
        .iter_mut()
        .find(|file| file.path == path)
        .ok_or("missing closure file")?
        .sha256 = hash.clone();
    let closure_bytes = closure.publication_bytes()?;
    Ok((value, closure, closure_bytes, path, hash))
}

fn rebuild_anchor_catalog(
    mut value: serde_json::Value,
    closure: &crate::source_closure::artifact_model::SourceClosureArtifact,
    closure_bytes: &[u8],
) -> Result<(SourceAnchorCatalog, Vec<u8>), String> {
    value["source_closure_sha256"] = sha256_hex(closure_bytes).into();
    let anchors: SourceAnchorCatalog =
        serde_json::from_value(value).map_err(|error| error.to_string())?;
    crate::source_closure::source_anchor::validation::CatalogValidator::validate_embedded_catalog(
        &anchors,
        closure,
        closure_bytes,
    )?;
    let anchor_bytes = generation::canonical(&anchors)?;
    Ok((anchors, anchor_bytes))
}

fn refresh_catalog_file_hashes(catalog: &mut Catalog, path: &str, hash: &str) {
    for item in catalog.rows.iter_mut().flat_map(|row| &mut row.occurrences) {
        if let Some(file) = &mut item.file
            && file.path == path
        {
            file.sha256 = hash.into();
        }
        for candidate in &mut item.candidates {
            if candidate.path == path {
                candidate.file_sha256 = hash.into();
            }
        }
    }
}

fn assert_forged_catalog_rejected(
    fixture: &Fixture,
    closure: &crate::source_closure::artifact_model::SourceClosureArtifact,
    closure_bytes: &[u8],
    anchors: &SourceAnchorCatalog,
    anchor_bytes: &[u8],
    catalog: &Catalog,
) -> Result<(), String> {
    let error = super::super::validation::validate_bytes(
        &generation::canonical(catalog)?,
        closure,
        closure_bytes,
        anchor_bytes,
        anchors,
        &fixture.sdk,
    )
    .err()
    .ok_or("self-consistent forged SDK source accepted")?;
    assert!(
        error.contains("SDK-authenticated source differs"),
        "{error}"
    );
    Ok(())
}
