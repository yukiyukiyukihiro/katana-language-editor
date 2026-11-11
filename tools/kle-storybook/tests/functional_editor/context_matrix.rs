use super::{
    authoring_fixtures::{AuthoringCase, TEXT},
    authoring_matrix::{assert_expected, expected_snapshot},
    context_route,
    document::assert_document,
    selection::select_all,
    support::Session,
};

const CONTEXT_PARTITIONS: [[&str; 5]; 6] = [
    ["bold", "italic", "strikethrough", "inline_code", "heading1"],
    [
        "heading2",
        "heading3",
        "bullet_list",
        "numbered_list",
        "blockquote",
    ],
    [
        "horizontal_rule",
        "insert_link",
        "insert_table",
        "code_text",
        "code_markdown",
    ],
    [
        "code_bash",
        "code_zsh",
        "code_mermaid",
        "code_drawio",
        "code_plantuml",
    ],
    [
        "code_json",
        "code_yaml",
        "code_toml",
        "code_rust",
        "code_typescript",
    ],
    [
        "code_javascript",
        "code_python",
        "code_html",
        "code_css",
        "code_sql",
    ],
];

#[test]
fn actual_kuc_context_routes_match_operations_01_to_05() -> Result<(), String> {
    run_context_partition(0)
}

#[test]
fn actual_kuc_context_routes_match_operations_06_to_10() -> Result<(), String> {
    run_context_partition(1)
}

#[test]
fn actual_kuc_context_routes_match_operations_11_to_15() -> Result<(), String> {
    run_context_partition(2)
}

#[test]
fn actual_kuc_context_routes_match_operations_16_to_20() -> Result<(), String> {
    run_context_partition(3)
}

#[test]
fn actual_kuc_context_routes_match_operations_21_to_25() -> Result<(), String> {
    run_context_partition(4)
}

#[test]
fn actual_kuc_context_routes_match_operations_26_to_30() -> Result<(), String> {
    run_context_partition(5)
}

fn run_context_partition(partition: usize) -> Result<(), String> {
    let start = partition * 5;
    let cases = &super::authoring_fixtures::CASES[start..start + 5];
    let mut failures = Vec::new();
    for case in cases {
        if let Err(error) = run_context_case(case) {
            failures.push(format!("{}: {error}", case.id));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(format!("context partition {partition}: {failures:#?}"))
    }
}

#[test]
fn context_partitions_cover_fixture_ids_at_exact_positions() {
    use std::collections::HashSet;

    let mut ids = HashSet::new();
    for (partition, expected_ids) in CONTEXT_PARTITIONS.iter().enumerate() {
        for (offset, expected_id) in expected_ids.iter().enumerate() {
            let position = partition * 5 + offset;
            let actual = super::authoring_fixtures::CASES[position].id;
            assert_eq!(actual, *expected_id, "fixture position {position}");
            assert!(ids.insert(actual), "duplicate fixture id {actual}");
        }
    }
    assert_eq!(ids.len(), 30);
}

fn run_context_case(case: &AuthoringCase) -> Result<(), String> {
    let expected = expected_snapshot(case.operation)?;
    let mut session = Session::new(TEXT, false)?;
    select_all(&mut session)?;
    assert_document(&session, TEXT, (0, 15), 1, (0, 0), false)?;
    context_route::activate(&mut session, case).map_err(|error| {
        format!(
            "{error}; actual context click trace={:?}",
            session.last_click_trace()
        )
    })?;
    assert_expected(&mut session, &expected)
}
