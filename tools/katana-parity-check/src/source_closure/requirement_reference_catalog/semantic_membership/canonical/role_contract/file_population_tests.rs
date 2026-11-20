use super::{RoleEntry, identity, reviewed_file_references};
use crate::source_closure::fingerprint::sha256_hex;
use crate::source_closure::requirement_reference_catalog::{
    model::{Catalog, FileIdentity},
    tests::sdk_fixture,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const PINS: &str = include_str!("../reviewed_file_references.json");
const PIN_SHA: &str = "sha256:82934825b92a7aaeac2501bdbbf796ed8975696bc81b3e6d5d53d21684fe21ed";
const LEGACY_FILES: usize = 210;
const FULL_FILES: usize = 230;
const ADDED_FILES: usize = 20;

type Key = (String, usize, String);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinRow {
    requirement: String,
    row_sha256: String,
    references: Vec<PinReference>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PinReference {
    ordinal: usize,
    reference_sha256: String,
}

#[derive(Serialize)]
struct FileReference<'a> {
    ordinal: usize,
    occurrence_sha256: String,
    files: Vec<&'a FileIdentity>,
}

pub(in crate::source_closure) fn verify(references: &Catalog) -> Result<usize, String> {
    let full = verified_keys(references)?;
    let expected = pinned_keys(references)?;
    assert_eq!(full.len(), FULL_FILES);
    assert_eq!(full, expected);
    let paths = super::reviewed_source_paths().collect::<Vec<_>>();
    let legacy = sdk_fixture::Fixture::load_with_paths(&paths)?;
    let old = verified_keys(&legacy.catalog)?;
    assert_eq!(old.len(), LEGACY_FILES);
    assert!(old.is_subset(&full));
    let added = full.difference(&old).collect::<Vec<_>>();
    assert_eq!(added.len(), ADDED_FILES);
    Ok(full.len())
}

fn verified_keys(references: &Catalog) -> Result<BTreeSet<Key>, String> {
    let entries = reviewed_file_references::entries(references)?;
    let mut result = BTreeSet::new();
    for entry in entries {
        let key = key(references, &entry)?;
        assert!(result.insert(key), "duplicate reviewed file reference");
    }
    Ok(result)
}

fn key(references: &Catalog, entry: &RoleEntry) -> Result<Key, String> {
    let row = references
        .rows
        .iter()
        .find(|row| row.requirement_id == entry.requirement_id)
        .ok_or("reviewed role row missing")?;
    let occurrence = row
        .occurrences
        .get(entry.ordinal)
        .ok_or("role occurrence missing")?;
    let reference = FileReference {
        ordinal: occurrence.ordinal,
        occurrence_sha256: identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?,
        files: occurrence.authenticated_files().collect(),
    };
    Ok((
        entry.requirement_id.clone(),
        entry.ordinal,
        identity::digest("kle.stage-b.reviewed-file-reference.v1", &reference)?,
    ))
}

fn pinned_keys(references: &Catalog) -> Result<BTreeSet<Key>, String> {
    assert_eq!(sha256_hex(PINS.as_bytes()), PIN_SHA);
    let pins: Vec<PinRow> = serde_json::from_str(PINS).map_err(|e| e.to_string())?;
    let mut result = BTreeSet::new();
    for pin in pins {
        let row = references
            .rows
            .iter()
            .find(|row| row.requirement_id == pin.requirement)
            .ok_or("pinned file reference row missing")?;
        assert_eq!(sha256_hex(row.raw_row.as_bytes()), pin.row_sha256);
        for reference in pin.references {
            assert!(
                result.insert((
                    pin.requirement.clone(),
                    reference.ordinal,
                    reference.reference_sha256
                )),
                "duplicate pinned reference"
            );
        }
    }
    assert_eq!(result.len(), FULL_FILES);
    Ok(result)
}
