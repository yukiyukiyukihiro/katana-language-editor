use super::{RequirementRow, SelectionOutcome, between_references};
use crate::source_closure::requirement_reference_catalog::{model::FileIdentity, rows};

fn row(cell: &str) -> Result<RequirementRow, String> {
    let document = format!("## Editor Parity Requirements\n| `test` | C/M | {cell} |\n");
    let mut row = rows::collect(&document)?
        .pop()
        .ok_or("missing test requirement")?;
    for item in &mut row.occurrences {
        if item.content.ends_with(".rs") {
            item.file = Some(FileIdentity {
                path: item.content.clone(),
                sha256: crate::source_closure::fingerprint::sha256_hex(item.content.as_bytes()),
            });
            item.selection = SelectionOutcome::FileOnly;
        }
    }
    Ok(row)
}

#[test]
fn bare_comma_and_semicolon_join_two_authenticated_sources() -> Result<(), String> {
    let row = row("`crates/a.rs`, `crates/b.rs`; `crates/c.rs`")?;
    let matched = row
        .occurrences
        .iter()
        .filter(|item| between_references(&row, item));
    assert_eq!(
        matched.map(|item| item.raw.as_str()).collect::<Vec<_>>(),
        [",", ";"]
    );
    Ok(())
}

#[test]
fn rejects_prose_untrusted_neighbors_and_code_punctuation() -> Result<(), String> {
    for cell in [
        "`crates/a.rs`, prose `crates/b.rs`",
        ", `crates/a.rs`",
        "`crates/a.rs` `,` `crates/b.rs`",
        "`crates/a.rs`, `missing.rs:unknown`",
    ] {
        let row = row(cell)?;
        assert!(
            !row.occurrences
                .iter()
                .any(|item| between_references(&row, item))
        );
    }
    Ok(())
}
