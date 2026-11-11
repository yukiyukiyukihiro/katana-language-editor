use super::{model::Occurrence, rows};

#[path = "cli_tests.rs"]
mod cli;
#[path = "declaration_tests.rs"]
mod declarations;
#[path = "file_set_tests.rs"]
mod file_sets;
#[path = "header_tests.rs"]
mod headers;
#[path = "occurrence_tests.rs"]
mod occurrences;
#[path = "path_tests.rs"]
mod paths;
#[path = "prefix_tests.rs"]
mod prefixes;
#[path = "row_selection_tests.rs"]
mod row_selection;
#[path = "sdk_tests.rs"]
mod sdk;
#[path = "sdk_fixture.rs"]
pub(in crate::source_closure) mod sdk_fixture;
#[path = "selector_tests.rs"]
mod selectors;
#[path = "tamper_tests.rs"]
mod tampering;
#[path = "workspace_sdk_tests.rs"]
mod workspace_sdk;

fn document(cell: &str) -> String {
    format!(
        "## Editor Parity Requirements\r\n| `R1` | status |{cell}| state |\r\n### Non-Aggregate Authoring Leaf Catalog\r\n"
    )
}

fn occurrence(reference: &str) -> Result<Occurrence, String> {
    rows::collect(&document(reference))?
        .into_iter()
        .next()
        .and_then(|row| row.occurrences.into_iter().next())
        .ok_or("fixture has no occurrence".into())
}
