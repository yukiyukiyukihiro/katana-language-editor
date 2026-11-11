use super::super::{
    generation,
    model::{DeclarationKind, SelectionOutcome},
    sources,
};
use super::sdk_fixture::Fixture;
use crate::source_closure::{
    fingerprint::sha256_hex,
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS},
};

#[test]
fn fixed_sdk_catalog_covers_all_145_rows_and_binds_actual_input_bytes() -> Result<(), String> {
    let fixture = Fixture::load()?;
    assert_catalog_is_bound_to_inputs(&fixture)?;
    assert_catalog_rebuilds_identically(&fixture)?;
    Ok(())
}

#[test]
fn layout_abbreviation_binds_the_fixed_integration_source() -> Result<(), String> {
    let relative = "tests/integration/editor/layout_persistence.rs";
    let full = "crates/katana-ui/tests/integration/editor/layout_persistence.rs";
    let fixture = Fixture::load_with_paths(&[full])?;
    let row = fixture
        .catalog
        .rows
        .iter()
        .find(|row| row.requirement_id == "view.layout-persistence")
        .ok_or("missing layout requirement")?;
    let occurrence = row
        .occurrences
        .iter()
        .find(|occurrence| occurrence.content == relative)
        .ok_or("missing layout source abbreviation")?;
    let source = occurrence
        .file
        .as_ref()
        .ok_or("layout source was not authenticated")?;
    assert_eq!(occurrence.selection, SelectionOutcome::FileOnly);
    assert_eq!(source.path, full);
    assert_eq!(source.sha256, sha256_hex(&fixture.sdk.read(full)?));
    Ok(())
}

fn assert_catalog_is_bound_to_inputs(fixture: &Fixture) -> Result<(), String> {
    let catalog = &fixture.catalog;
    assert_eq!(catalog.rows.len(), 145);
    assert_eq!(
        catalog.requirements_sha256,
        sha256_hex(REQUIREMENTS.as_bytes())
    );
    assert_eq!(
        catalog.alias_ledger_sha256,
        sha256_hex(ALIAS_LEDGER.as_bytes())
    );
    assert_eq!(
        catalog.source_closure_sha256,
        sha256_hex(&fixture.closure_bytes)
    );
    assert_eq!(
        catalog.source_anchor_sha256,
        sha256_hex(&fixture.anchor_bytes)
    );
    assert_eq!(
        catalog.cargo_lock_sha256,
        sha256_hex(&fixture.sdk.read("Cargo.lock")?)
    );
    assert!(catalog.diagnostic_only);
    assert!(!catalog.execution && !catalog.passing);
    Ok(())
}

fn assert_catalog_rebuilds_identically(fixture: &Fixture) -> Result<(), String> {
    let bytes = generation::canonical(&fixture.catalog)?;
    fixture.validate(&bytes)?;
    let rebuilt = generation::build(
        &fixture.closure,
        &fixture.closure_bytes,
        &fixture.anchor_bytes,
        &fixture.anchors,
        &fixture.sdk,
    )?;
    assert_eq!(bytes, generation::canonical(&rebuilt)?);
    Ok(())
}

#[test]
fn three_known_local_references_use_sdk_declarations_not_same_file_typedefs() -> Result<(), String>
{
    let fixture = Fixture::load()?;
    for (id, name) in [
        ("workspace-search.modal-tabs", "show"),
        (
            "workspace-search.filename-filter-family",
            "show_filename_tab",
        ),
        ("workspace-search.markdown-history-family", "show_md_tab"),
    ] {
        assert_known_local_reference(&fixture, id, name)?;
    }
    Ok(())
}

fn assert_known_local_reference(fixture: &Fixture, id: &str, name: &str) -> Result<(), String> {
    let row = fixture
        .catalog
        .rows
        .iter()
        .find(|row| row.requirement_id == id)
        .ok_or("missing known row")?;
    let item = row
        .occurrences
        .iter()
        .find(|item| item.content.ends_with(name))
        .ok_or("missing local occurrence")?;
    assert!(!item.candidates.is_empty(), "{id}");
    assert!(
        item.candidates
            .iter()
            .any(|candidate| candidate.kind == DeclarationKind::ImplMethod)
    );
    assert_local_candidates_are_authenticated(fixture, item)?;
    Ok(())
}

fn assert_local_candidates_are_authenticated(
    fixture: &Fixture,
    item: &super::super::model::Occurrence,
) -> Result<(), String> {
    for candidate in &item.candidates {
        let sdk = fixture.sdk.read(&candidate.path)?;
        assert_eq!(
            sdk.get(candidate.span.start..candidate.span.end),
            Some(candidate.raw.as_bytes())
        );
        assert_eq!(candidate.file_sha256, sha256_hex(&sdk));
        assert!(!candidate.unresolved.is_empty());
    }
    Ok(())
}

#[test]
fn each_replace_requirement_retains_trait_line_six_and_impl_line_twenty_five() -> Result<(), String>
{
    let fixture = Fixture::load()?;
    for id in ["replace.current", "replace.all"] {
        assert_replace_lines(&fixture, id)?;
    }
    Ok(())
}

fn assert_replace_lines(fixture: &Fixture, id: &str) -> Result<(), String> {
    let row = fixture
        .catalog
        .rows
        .iter()
        .find(|row| row.requirement_id == id)
        .ok_or("missing replacement row")?;
    let items = row
        .occurrences
        .iter()
        .filter(|item| {
            item.content
                .ends_with("DocumentEditOps::handle_replace_text")
        })
        .collect::<Vec<_>>();
    assert_eq!(items.len(), 1);
    let item = items[0];
    assert_eq!(item.selection, SelectionOutcome::MultipleCandidates);
    assert_eq!(item.candidates.len(), 2);
    let mut lines = Vec::new();
    for candidate in &item.candidates {
        lines.push(candidate_start_line(fixture, candidate)?);
    }
    lines.sort();
    assert_eq!(lines, [6, 25]);
    Ok(())
}

#[test]
fn missing_or_changed_sdk_sources_fail_instead_of_becoming_unresolved() -> Result<(), String> {
    let fixture = Fixture::load()?;
    let mut closure = fixture.closure.clone();
    closure.files.first_mut().ok_or("no source files")?.sha256 = sha256_hex(b"forged");
    assert!(sources::load(&closure, &fixture.sdk).is_err());
    closure.files.first_mut().ok_or("no source files")?.path =
        "crates/katana-ui/src/missing-catalog-regression.rs".into();
    assert!(sources::load(&closure, &fixture.sdk).is_err());
    Ok(())
}

#[test]
fn authenticated_bytes_do_not_hide_hash_utf8_or_ast_failures() {
    for bytes in [b"\xff".as_slice(), b"fn invalid".as_slice()] {
        assert!(sources::authenticate("file.rs", bytes, &sha256_hex(bytes)).is_err());
    }
    assert!(sources::authenticate("file.rs", b"fn valid() {}", "different").is_err());
}

fn candidate_start_line(
    fixture: &Fixture,
    candidate: &super::super::model::Candidate,
) -> Result<usize, String> {
    let bytes = fixture.sdk.read(&candidate.path)?;
    let prefix = bytes
        .get(..candidate.span.start)
        .ok_or("candidate outside SDK source")?;
    Ok(prefix.iter().filter(|byte| **byte == b'\n').count() + 1)
}
