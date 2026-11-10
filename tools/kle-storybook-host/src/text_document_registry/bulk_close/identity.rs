use super::support::{
    NAMES, Operation, assert_layout, assert_queue, capture, closed_slots, loaded,
};
use super::{Record, TestResult, TextDocumentRegistry, with_fs, write};
use crate::FunctionalEditorHost;
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use std::{fs, path::Path};

type Row = (
    Operation,
    usize,
    usize,
    &'static [usize],
    usize,
    &'static [usize],
);
const DUPLICATE_ROWS: &[Row] = &[
    (Operation::Other, 0, 3, &[0, 2], 1, &[1, 3]),
    (Operation::Right, 1, 2, &[0, 1], 0, &[2, 3]),
    (Operation::Right, usize::MAX, 2, &[0, 1, 2, 3], 0, &[]),
    (Operation::Left, 0, 2, &[0, 1, 2, 3], 0, &[]),
    (Operation::Left, 1, 0, &[1, 2, 3], 1, &[0]),
];
const PARENT_ROWS: &[Row] = &[
    (Operation::Other, 0, 3, &[0], 0, &[1, 2, 3]),
    (Operation::Right, 1, 2, &[0, 1], 1, &[2, 3]),
    (Operation::Left, 1, 0, &[1, 2, 3], 0, &[0]),
];

#[test]
fn duplicate_paths_keep_other_last_match_and_directional_first_match() -> TestResult {
    with_fs(|root| {
        for row in DUPLICATE_ROWS {
            let registry = aliases(root, true)?;
            assert_eq!(registry.records[0].raw_path, registry.records[2].raw_path);
            assert_ne!(
                registry.records[0].raw_path.as_os_str(),
                registry.records[2].raw_path.as_os_str()
            );
            assert!(!super::same_host(
                explicit_text(&registry.records[0])?,
                explicit_text(&registry.records[2])?
            ));
            assert_row(registry, row)?;
        }
        Ok(())
    })
}

#[test]
fn parent_alias_is_a_distinct_key_even_when_it_reads_the_same_file() -> TestResult {
    with_fs(|root| {
        fs::create_dir(root.join("child"))?;
        for row in PARENT_ROWS {
            let registry = aliases(root, false)?;
            assert_ne!(registry.records[0].raw_path, registry.records[2].raw_path);
            assert_eq!(
                fs::canonicalize(&registry.records[0].raw_path)?,
                fs::canonicalize(&registry.records[2].raw_path)?
            );
            assert_row(registry, row)?;
        }
        Ok(())
    })
}

fn aliases(root: &Path, dotted: bool) -> TestResult<TextDocumentRegistry> {
    let mut registry = loaded(root, NAMES, &[])?;
    let plain = write(root, "a", b"same file")?;
    let first = if dotted {
        root.join(".").join("a")
    } else {
        plain.clone()
    };
    let second = if dotted {
        plain
    } else {
        root.join("child").join("..").join("a")
    };
    for (slot, path) in [(0, first), (2, second)] {
        let host = FunctionalEditorHost::with_file(&path, false)?;
        registry.records[slot] = Record::new(path, RecordContent::Text(host), false);
    }
    Ok(registry)
}

fn assert_row(mut registry: TextDocumentRegistry, row: &Row) -> TestResult {
    let &(operation, index, old, kept, active, closed) = row;
    registry.active = Some(old);
    let before = capture(&registry)?;
    let disk = read_disk(&before)?;
    operation.apply(&mut registry, index);
    assert_layout(&registry, &before, kept, Some(active))?;
    assert_queue(&registry, &closed_slots(&before, closed));
    assert_eq!(read_disk(&before)?, disk);
    Ok(())
}

fn read_disk(before: &[super::support::Saved]) -> TestResult<Vec<Vec<u8>>> {
    before
        .iter()
        .map(|item| fs::read(&item.path))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}
