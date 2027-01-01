use super::{Catalog, SourceIndex, collect_row_facts, identity, typed_context};
use crate::source_closure::requirement_reference_catalog::tests::sdk_fixture::Fixture;

const REQUIREMENT: &str = "shortcut.command-inventory-family";

fn inventory_fixture() -> Result<Fixture, String> {
    let paths = super::super::role_contract::reviewed_source_paths().collect::<Vec<_>>();
    let mut fixture = Fixture::load_with_paths(&paths)?;
    fixture
        .catalog
        .rows
        .retain(|row| row.requirement_id == REQUIREMENT);
    Ok(fixture)
}

fn index<'a>(fixture: &Fixture, refs: &'a Catalog) -> Result<SourceIndex<'a>, String> {
    let mut index = SourceIndex::new();
    for file in refs
        .rows
        .iter()
        .flat_map(|row| &row.occurrences)
        .flat_map(|occurrence| occurrence.authenticated_files())
    {
        let text = String::from_utf8(fixture.sdk.read(&file.path)?).map_err(|e| e.to_string())?;
        index.insert(
            file.path.as_str(),
            (file.sha256.as_str(), typed_context::collect(&text)?.into()),
        );
    }
    Ok(index)
}

#[test]
fn file_set_keeps_typed_anchors_for_every_member_in_order() -> Result<(), String> {
    let fixture = inventory_fixture()?;
    let [row] = fixture.catalog.rows.as_slice() else {
        return Err("missing inventory row".into());
    };
    let occurrence = row
        .occurrences
        .first()
        .ok_or("missing inventory file set")?;
    let occurrence_id = identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?;
    let facts = collect_row_facts(&fixture.catalog, &index(&fixture, &fixture.catalog)?)?;
    let paths = facts
        .anchor
        .iter()
        .filter(|fact| fact.occurrence_identity == occurrence_id && fact.anchor.name == "get")
        .map(|fact| fact.path.as_str())
        .collect::<Vec<_>>();
    let expected = occurrence
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>();
    assert_eq!(paths, expected);
    assert_eq!(expected.len(), 3);
    Ok(())
}

#[test]
fn rejects_missing_or_changed_hash_for_any_file_set_member() -> Result<(), String> {
    let fixture = inventory_fixture()?;
    let refs = &fixture.catalog;
    let row = refs.rows.first().ok_or("missing inventory row")?;
    let occurrence = row
        .occurrences
        .first()
        .ok_or("missing inventory file set")?;
    let mut index = index(&fixture, refs)?;
    for member in &occurrence.files {
        let path = member.path.as_str();
        let (sha, anchors) = index.remove(path).ok_or("member missing from test index")?;
        assert_eq!(
            collect_row_facts(refs, &index).err(),
            Some(format!("typed fact source missing: {path}")),
        );
        index.insert(path, ("different", anchors));
        assert_eq!(
            collect_row_facts(refs, &index).err(),
            Some(format!("typed fact source SHA differs: {path}")),
        );
        let (_, anchors) = index
            .remove(path)
            .ok_or("changed member missing from test index")?;
        index.insert(path, (sha, anchors));
    }
    Ok(())
}
