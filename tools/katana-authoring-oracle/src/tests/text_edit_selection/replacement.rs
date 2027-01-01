use super::{SelectionCase, check_after, initialize, set_and_check_before};
use katana_language_editor::{
    editing::{ByteSelection, DocumentSnapshot},
    search::{SearchEngine, SearchOptions},
};

#[test]
fn search_current_and_all_match_actual_text_edit_at_exact_vs16_boundary() -> Result<(), String> {
    for (current, after) in [(Some(0), "日⭐️本x"), (None, "日⭐️本⭐️")] {
        compare_replacement(
            &SelectionCase {
                name: "search-replacement-exact-vs16",
                before: "日x本x",
                after,
                cursor: (2, 4),
                expected_cursor: (2, 4),
                before_selection: ByteSelection::new(8, 4),
                expected_selection: ByteSelection::new(12, 6),
            },
            "x",
            "⭐️",
            current,
        )?;
    }
    Ok(())
}

#[test]
fn search_current_and_all_match_actual_text_edit_at_combining_boundary() -> Result<(), String> {
    for current in [Some(0), None] {
        compare_replacement(
            &SelectionCase {
                name: "search-replacement-combining-boundary",
                before: "Ae\u{301}B e\u{301}",
                after: "日本e\u{301}B e\u{301}",
                cursor: (2, 3),
                expected_cursor: (2, 3),
                before_selection: ByteSelection::new(4, 2),
                expected_selection: ByteSelection::new(7, 6),
            },
            "A",
            "日本",
            current,
        )?;
    }
    Ok(())
}

#[test]
fn search_current_and_all_match_actual_text_edit_crlf_and_end_clamp() -> Result<(), String> {
    for (current, after, expected_cursor, expected_selection) in [
        (Some(0), "⭐️日 a\r\n本", (3, 8), ByteSelection::new(16, 9)),
        (None, "⭐️日 ⭐️本", (3, 7), ByteSelection::new(19, 9)),
    ] {
        compare_replacement(
            &SelectionCase {
                name: "search-replacement-crlf-clamp",
                before: "a\r\n日 a\r\n本",
                after,
                cursor: (3, 8),
                expected_cursor,
                before_selection: ByteSelection::new(10, 3),
                expected_selection,
            },
            "a\r\n",
            "⭐️",
            current,
        )?;
    }
    Ok(())
}

// 両runnerが共有するため、0.36.1固定版と0.36.2互換版の実行証跡は分ける。
fn compare_replacement(
    case: &SelectionCase,
    query: &str,
    replacement: &str,
    current: Option<usize>,
) -> Result<(), String> {
    let mut edit = initialize(case)?;
    set_and_check_before(&mut edit, case)?;
    let after = replacement_snapshot(case, query, replacement, current)?;
    assert_eq!(after.text(), case.after, "{} search text", case.name);
    assert_eq!(
        after.selection(),
        case.expected_selection,
        "{} search selection",
        case.name
    );
    assert_eq!(after.revision(), 8);
    edit.text = after.text().to_owned();
    check_after(&mut edit, case)
}

fn replacement_snapshot(
    case: &SelectionCase,
    query: &str,
    replacement: &str,
    current: Option<usize>,
) -> Result<DocumentSnapshot, String> {
    let before = DocumentSnapshot::new(case.before, case.before_selection, 7, false)
        .map_err(|error| error.to_string())?;
    let found = SearchEngine::search(&before, query, SearchOptions::default())
        .map_err(|error| error.to_string())?;
    let transaction = match current {
        Some(index) => SearchEngine::replace_current(&before, &found, index, replacement),
        None => SearchEngine::replace_all(&before, &found, replacement),
    }
    .map_err(|error| error.to_string())?;
    transaction
        .apply(&before)
        .map_err(|error| error.to_string())
}
