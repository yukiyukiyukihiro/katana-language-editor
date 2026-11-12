use super::{
    Occurrence, ReferenceKind, RequirementRow, Role, SelectionOutcome, SemanticUnresolved, Target,
    between_references, open_obligations,
};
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

#[test]
fn reviewed_file_keeps_the_execution_obligation_without_a_second_source_blocker()
-> Result<(), String> {
    let (source, targets) = execution_only_fixture()?;
    assert_eq!(
        open_obligations(&source, true, &targets),
        ["behavior_and_execution_not_proven"]
    );
    assert_eq!(source.unresolved, [SemanticUnresolved::ExecutionEffect]);
    Ok(())
}

#[test]
fn unreviewed_or_mixed_reasons_still_block_source_collection() -> Result<(), String> {
    let (mut source, targets) = execution_only_fixture()?;
    let legacy = "v1_unresolved_retained";
    for open in [
        open_obligations(&source, false, &targets),
        open_obligations(&source, true, &[]),
    ] {
        assert!(open.iter().any(|reason| reason == legacy));
    }
    source.unresolved.push(SemanticUnresolved::Dispatch);
    assert_eq!(
        open_obligations(&source, true, &targets),
        ["behavior_and_execution_not_proven", legacy]
    );
    Ok(())
}

fn execution_only_fixture() -> Result<(Occurrence, [Target; 1]), String> {
    let row = row("`crates/a.rs`")?;
    let mut source = row
        .occurrences
        .into_iter()
        .next()
        .ok_or("reference missing")?;
    let identity = source.file.clone().ok_or("file identity missing")?;
    source.unresolved = vec![SemanticUnresolved::ExecutionEffect];
    Ok((
        source,
        [Target::File {
            role: Role::File,
            identity,
        }],
    ))
}

const MISSING_TYPED_SOURCE_CASES: [(SemanticUnresolved, ReferenceKind, SelectionOutcome); 3] = [
    (
        SemanticUnresolved::NoDeclaration,
        ReferenceKind::FileAndSymbol,
        SelectionOutcome::NoCandidate,
    ),
    (
        SemanticUnresolved::ExternalMeaning,
        ReferenceKind::Symbol,
        SelectionOutcome::Unsupported,
    ),
    (
        SemanticUnresolved::UnsupportedSyntax,
        ReferenceKind::Unknown,
        SelectionOutcome::Unsupported,
    ),
];

#[test]
fn a_file_role_alone_cannot_resolve_a_missing_typed_source() -> Result<(), String> {
    let (mut occurrence, targets) = execution_only_fixture()?;
    let file = occurrence.file.clone();
    for (reason, kind, selection) in MISSING_TYPED_SOURCE_CASES {
        occurrence.file = if kind == ReferenceKind::FileAndSymbol {
            file.clone()
        } else {
            None
        };
        occurrence.unresolved = vec![reason];
        occurrence.kind = kind;
        occurrence.selection = selection;
        assert!(
            open_obligations(&occurrence, true, &targets)
                .iter()
                .any(|reason| reason == "v1_unresolved_retained")
        );
    }
    Ok(())
}
