use super::{
    super::{generation, model::Catalog},
    sdk_fixture::Fixture,
};

#[test]
fn header_identity_and_diagnostic_flags_cannot_be_changed() -> Result<(), String> {
    let fixture = Fixture::load()?;
    for key in [
        "requirements_sha256",
        "alias_ledger_sha256",
        "cargo_lock_sha256",
        "source_anchor_sha256",
        "source_closure_sha256",
        "rule_revision",
        "schema",
        "katana_revision",
    ] {
        let mut value =
            serde_json::to_value(&fixture.catalog).map_err(|error| error.to_string())?;
        value[key] = "forged".into();
        reject_value(&fixture, value)?;
    }
    let mut changed = fixture.catalog.clone();
    changed.root.katana_tree_fingerprint = "different-root".into();
    assert!(fixture.validate(&generation::canonical(&changed)?).is_err());
    for key in ["diagnostic_only", "execution", "passing"] {
        let mut value =
            serde_json::to_value(&fixture.catalog).map_err(|error| error.to_string())?;
        let current = value[key].as_bool().ok_or("missing flag")?;
        value[key] = (!current).into();
        reject_value(&fixture, value)?;
    }
    Ok(())
}

#[test]
fn all_nested_object_types_deny_unknown_fields() -> Result<(), String> {
    let fixture = Fixture::load()?;
    let pointers = unknown_field_pointers(&fixture)?;
    for pointer in pointers {
        assert_unknown_field_is_rejected(&fixture, &pointer)?;
    }
    Ok(())
}

#[test]
fn noncanonical_catalog_closure_and_anchor_bytes_are_rejected() -> Result<(), String> {
    let fixture = Fixture::load()?;
    assert_noncanonical_catalog_is_rejected(&fixture)?;
    assert_noncanonical_sources_are_rejected(&fixture)?;
    Ok(())
}

fn reject_value(fixture: &Fixture, value: serde_json::Value) -> Result<(), String> {
    let catalog: Catalog = serde_json::from_value(value).map_err(|error| error.to_string())?;
    assert!(fixture.validate(&generation::canonical(&catalog)?).is_err());
    Ok(())
}

fn unknown_field_pointers(fixture: &Fixture) -> Result<Vec<String>, String> {
    let mut pointers = vec![
        "".into(),
        "/root".into(),
        "/rows/0".into(),
        "/rows/0/occurrences/0".into(),
        "/rows/0/row_span".into(),
    ];
    pointers.extend(candidate_object_pointers(fixture)?);
    Ok(pointers)
}

fn candidate_object_pointers(fixture: &Fixture) -> Result<Vec<String>, String> {
    let row = fixture
        .catalog
        .rows
        .iter()
        .position(|row| row.requirement_id == "replace.current")
        .ok_or("missing row")?;
    let item = fixture.catalog.rows[row]
        .occurrences
        .iter()
        .position(|item| item.candidates.len() == 2)
        .ok_or("missing candidates")?;
    let base = format!("/rows/{row}/occurrences/{item}");
    let mut pointers = Vec::new();
    for suffix in [
        "/file",
        "/candidates/1",
        "/candidates/1/span",
        "/candidates/1/impl_context",
        "/candidates/1/impl_context/self_type",
        "/candidates/1/ancestors/0",
        "/candidates/1/ancestors/0/evidence",
    ] {
        pointers.push(format!("{base}{suffix}"));
    }
    Ok(pointers)
}

fn assert_unknown_field_is_rejected(fixture: &Fixture, pointer: &str) -> Result<(), String> {
    let mut value = serde_json::to_value(&fixture.catalog).map_err(|error| error.to_string())?;
    value
        .pointer_mut(pointer)
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| format!("missing object {pointer}"))?
        .insert("unexpected".into(), true.into());
    assert!(
        serde_json::from_value::<Catalog>(value).is_err(),
        "{pointer}"
    );
    Ok(())
}

fn assert_noncanonical_catalog_is_rejected(fixture: &Fixture) -> Result<(), String> {
    let mut bytes = generation::canonical(&fixture.catalog)?;
    bytes.push(b' ');
    assert!(fixture.validate(&bytes).is_err());
    Ok(())
}

fn assert_noncanonical_sources_are_rejected(fixture: &Fixture) -> Result<(), String> {
    let mut anchors = fixture.anchor_bytes.clone();
    anchors.push(b' ');
    assert!(
        generation::build(
            &fixture.closure,
            &fixture.closure_bytes,
            &anchors,
            &fixture.anchors,
            &fixture.sdk
        )
        .is_err()
    );
    let mut closure = fixture.closure_bytes.clone();
    closure.push(b' ');
    assert!(
        generation::build(
            &fixture.closure,
            &closure,
            &fixture.anchor_bytes,
            &fixture.anchors,
            &fixture.sdk
        )
        .is_err()
    );
    Ok(())
}
