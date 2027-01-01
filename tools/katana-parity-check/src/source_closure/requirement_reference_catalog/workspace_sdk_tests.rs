use super::super::model::{DeclarationKind, SelectionOutcome};
use super::sdk_fixture::Fixture;
use crate::source_closure::fingerprint::sha256_hex;

#[test]
fn workspace_matching_and_history_references_select_authenticated_impl_methods()
-> Result<(), String> {
    let fixture = Fixture::load()?;
    assert_history_references(&fixture)?;

    /* WHY: 構文上の参照成立を、意味分類・実行効果の合格へ昇格させない。 */
    assert!(fixture.catalog.diagnostic_only);
    assert!(!fixture.catalog.execution && !fixture.catalog.passing);
    Ok(())
}

#[test]
fn filename_filter_references_select_authenticated_impl_methods() -> Result<(), String> {
    let fixture = Fixture::load()?;
    assert_filename_references(&fixture)?;

    /* WHY: 固定SDKの構文認証はprivate parserやruntime動作の証明ではない。 */
    assert!(fixture.catalog.diagnostic_only);
    assert!(!fixture.catalog.execution && !fixture.catalog.passing);
    Ok(())
}

fn assert_authenticated_method(
    fixture: &Fixture,
    row: &super::super::model::RequirementRow,
    path: &str,
    symbol: &str,
    occurrence_error: &str,
    method_error: &str,
) -> Result<(), String> {
    let reference = format!("{path}:{symbol}");
    let occurrences = row
        .occurrences
        .iter()
        .filter(|item| item.content == reference)
        .collect::<Vec<_>>();
    assert_eq!(occurrences.len(), 1, "{reference}");
    let item = occurrences.first().ok_or(occurrence_error)?;
    assert_eq!(item.selection, SelectionOutcome::UniqueSyntacticCandidate);
    assert_eq!(item.candidates.len(), 1, "{reference}");
    let candidate = item.candidates.first().ok_or(method_error)?;
    assert_eq!(candidate.path, path);
    assert_eq!(candidate.kind, DeclarationKind::ImplMethod);
    let bytes = fixture.sdk.read(path)?;
    assert_eq!(candidate.file_sha256, sha256_hex(&bytes));
    assert_eq!(
        bytes.get(candidate.span.start..candidate.span.end),
        Some(candidate.raw.as_bytes())
    );
    assert!(!candidate.unresolved.is_empty());
    Ok(())
}

const HISTORY_REFERENCES: &[(&str, &str)] = &[
    (
        "crates/katana-core/src/search/mod.rs",
        "WorkspaceSearchOps::search_workspace",
    ),
    (
        "crates/katana-core/src/search/types.rs",
        "SearchHistory::push_term",
    ),
    (
        "crates/katana-core/src/search/types.rs",
        "SearchHistory::remove_term",
    ),
    (
        "crates/katana-core/src/search/types.rs",
        "SearchHistory::clear",
    ),
];

const FILENAME_REFERENCES: &[(&str, &str)] = &[
    (
        "crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs",
        "FilenameTabOps::show_filename_tab",
    ),
    (
        "crates/katana-ui/src/views/modals/search_tabs/utils.rs",
        "SearchUtilsOps::build_regexes",
    ),
    (
        "crates/katana-ui/src/shell_logic/logic.rs",
        "ShellLogicOps::collect_matches",
    ),
    (
        "crates/katana-ui/src/state/search.rs",
        "SearchState::clear_workspace_scoped_results",
    ),
];

fn assert_history_references(fixture: &Fixture) -> Result<(), String> {
    assert_reference_set(
        fixture,
        "workspace-search.markdown-history-family",
        HISTORY_REFERENCES,
        "workspace Markdown requirement is missing",
        "missing workspace occurrence",
        "missing workspace method",
    )
}

fn assert_filename_references(fixture: &Fixture) -> Result<(), String> {
    assert_reference_set(
        fixture,
        "workspace-search.filename-filter-family",
        FILENAME_REFERENCES,
        "filename-filter requirement is missing",
        "missing filename-filter occurrence",
        "missing filename-filter method",
    )
}

fn assert_reference_set(
    fixture: &Fixture,
    requirement_id: &str,
    references: &[(&str, &str)],
    row_error: &str,
    occurrence_error: &str,
    method_error: &str,
) -> Result<(), String> {
    let row = fixture
        .catalog
        .rows
        .iter()
        .find(|row| row.requirement_id == requirement_id)
        .ok_or(row_error)?;
    for (path, symbol) in references {
        assert_authenticated_method(fixture, row, path, symbol, occurrence_error, method_error)?;
    }
    Ok(())
}
