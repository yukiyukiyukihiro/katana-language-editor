use super::super::{
    generation,
    model::{Candidate, Occurrence, ReferenceKind, SelectionOutcome, SemanticUnresolved},
    reference_selector::ReferenceSelector,
    row_selection, rows,
    sources::{self, SourceIndex},
};
use super::sdk_fixture::Fixture;
use crate::source_closure::source_requirement_alias_ledger::{
    REQUIREMENTS, RequirementSourceAliasLedger,
};

#[test]
fn shared_rows_equal_every_sdk_row_without_sorting_or_projection() -> Result<(), String> {
    let fixture = Fixture::load()?;
    let aliases = RequirementSourceAliasLedger::verified_alias_entries()?;
    let sources = sources::load(&fixture.closure, &fixture.sdk)?;
    let selected = row_selection::collect(&aliases, &sources)?;
    assert_eq!(selected.len(), 145);
    assert_eq!(selected, fixture.catalog.rows);
    assert_eq!(
        generation::canonical(&selected)?,
        generation::canonical(&fixture.catalog.rows)?
    );
    Ok(())
}

#[test]
fn empty_index_retains_all_rows_occurrences_and_unresolved_order() -> Result<(), String> {
    let mut expected = rows::collect(REQUIREMENTS)?;
    for row in &mut expected {
        for occurrence in &mut row.occurrences {
            let reason = missing_index_reason(occurrence);
            occurrence.unresolved = vec![reason];
        }
    }
    let selected = row_selection::collect(&[], &SourceIndex::new())?;
    assert_eq!(selected.len(), 145);
    for (actual, expected) in selected.iter().zip(expected) {
        assert_eq!(actual, &expected, "{}", expected.requirement_id);
    }
    Ok(())
}

fn missing_index_reason(occurrence: &Occurrence) -> SemanticUnresolved {
    if ReferenceSelector::parse(occurrence).is_some()
        || occurrence.content == "state/{scroll.rs,scroll_sync/mod.rs}"
        || occurrence.content == "crates/katana-ui/src/views/top_bar/tab_bar/**"
    {
        SemanticUnresolved::PathNotAuthenticated
    } else if occurrence.kind == ReferenceKind::Symbol {
        SemanticUnresolved::ExternalMeaning
    } else {
        SemanticUnresolved::UnsupportedSyntax
    }
}

#[test]
fn shared_rows_keep_input_candidate_order_and_multiple_unresolved() -> Result<(), String> {
    let index = replacement_sources()?;
    let expected = &index.values().next().ok_or("missing source")?.declarations;
    let selected = row_selection::collect(&[], &index)?;
    for id in ["replace.current", "replace.all"] {
        let row = selected
            .iter()
            .find(|row| row.requirement_id == id)
            .ok_or("missing row")?;
        let item = row
            .occurrences
            .iter()
            .find(|item| {
                item.content
                    .ends_with("DocumentEditOps::handle_replace_text")
            })
            .ok_or("missing occurrence")?;
        assert_multiple_candidates(item, expected);
    }
    Ok(())
}

fn assert_multiple_candidates(item: &Occurrence, expected: &[Candidate]) {
    assert_eq!(item.selection, SelectionOutcome::MultipleCandidates);
    assert_eq!(item.candidates, expected);
    assert_eq!(
        item.unresolved,
        vec![
            SemanticUnresolved::MultipleDeclarations,
            SemanticUnresolved::TypeAlias,
            SemanticUnresolved::Import,
            SemanticUnresolved::Dispatch,
            SemanticUnresolved::ControlFlow,
            SemanticUnresolved::MacroExpansion,
            SemanticUnresolved::ExecutionEffect,
        ]
    );
}

fn replacement_sources() -> Result<SourceIndex, String> {
    let path = "crates/katana-ui/src/app/document_edit.rs";
    let source = "trait DocumentEditOps { fn handle_replace_text(&self); } \
                  impl DocumentEditOps for Editor { fn handle_replace_text(&self) {} }";
    let mut file = sources::authenticate(
        path,
        source.as_bytes(),
        &crate::source_closure::fingerprint::sha256_hex(source.as_bytes()),
    )?;
    assert_eq!(file.declarations.len(), 2);
    file.declarations.reverse();
    let mut index = SourceIndex::new();
    index.insert(path.into(), file);
    Ok(index)
}

#[test]
fn noncanonical_anchor_error_still_precedes_sdk_authentication() -> Result<(), String> {
    let fixture = Fixture::load()?;
    let mut closure = fixture.closure.clone();
    closure.files.first_mut().ok_or("no source files")?.sha256 = "changed".into();
    let mut noncanonical = fixture.anchor_bytes.clone();
    noncanonical.push(b' ');
    let result = generation::build(
        &closure,
        &fixture.closure_bytes,
        &noncanonical,
        &fixture.anchors,
        &fixture.sdk,
    );
    assert!(matches!(result, Err(error) if error == "source anchor catalog is not canonical JSON"));
    Ok(())
}

#[test]
fn unqualified_image_document_member_uses_only_the_reviewed_same_row_source() -> Result<(), String>
{
    const PATH: &str = "crates/katana-ui/src/app/image_document.rs";
    let fixture = Fixture::load_with_paths(&[PATH])?;
    let row = fixture
        .catalog
        .rows
        .iter()
        .find(|row| row.requirement_id == "document.multi-tab-state")
        .ok_or("missing image document requirement")?;
    let item = row
        .occurrences
        .get(12)
        .ok_or("missing image document symbol")?;
    assert_eq!(item.content, "ImageDocumentOps::replacement_for_unloaded");
    assert_eq!(item.kind, ReferenceKind::Symbol);
    assert_eq!(item.selection, SelectionOutcome::UniqueSyntacticCandidate);
    let file = item.file.as_ref().ok_or("missing image document file")?;
    assert_eq!(file.path, PATH);
    assert_eq!(row.occurrences[10].file.as_ref(), Some(file));
    assert!(matches!(item.candidates.as_slice(), [candidate]
        if candidate.name == "replacement_for_unloaded" && candidate.path == PATH));
    assert!(
        item.unresolved
            .contains(&SemanticUnresolved::ExecutionEffect)
    );
    fixture.validate(&generation::canonical(&fixture.catalog)?)
}
