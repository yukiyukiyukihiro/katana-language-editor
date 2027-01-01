use super::history_checks::{assert_histories, prepared};
use super::support::{REMOVALS, Saved, assert_layout, assert_queue, capture, closed_slots};
use super::{TestResult, with_fs};
use std::{fs, io, path::Path};

const FIXTURE_DOCUMENT_COUNT: usize = 4;
const CLOSED_READONLY_SLOT: usize = 3;

#[test]
fn deleted_loaded_files_do_not_gate_bulk_close_or_reload_retained_hosts() -> TestResult {
    with_fs(|root| check_operations(root, true))
}

#[test]
fn externally_rewritten_files_are_not_reloaded_or_overwritten_by_bulk_close() -> TestResult {
    with_fs(|root| check_operations(root, false))
}

fn check_operations(root: &Path, deleted: bool) -> TestResult {
    for (operation, index) in REMOVALS {
        let mut registry = prepared(root)?;
        let before = capture(&registry)?;
        let original = before
            .iter()
            .map(|item| fs::read(&item.path))
            .collect::<Result<Vec<_>, _>>()?;
        let expected: [Vec<u8>; FIXTURE_DOCUMENT_COUNT] =
            [b"A".to_vec(), b"B".to_vec(), b"C".to_vec(), b"D".to_vec()];
        assert_eq!(original, expected);
        mutate_files(&before, deleted)?;
        operation.apply(&mut registry, index);
        assert_layout(&registry, &before, &[0, 2], Some(0))?;
        assert_queue(
            &registry,
            &closed_slots(&before, &[1, CLOSED_READONLY_SLOT]),
        );
        assert_files(&before, deleted)?;
        assert_histories(&before)?;
        assert_files(&before, deleted)?;
    }
    Ok(())
}

fn mutate_files(before: &[Saved], deleted: bool) -> TestResult {
    for item in before {
        if deleted {
            fs::remove_file(&item.path)?;
        } else {
            fs::write(&item.path, b"external")?;
        }
    }
    Ok(())
}

fn assert_files(before: &[Saved], deleted: bool) -> TestResult {
    for item in before {
        if deleted {
            let error = fs::read(&item.path)
                .err()
                .ok_or("deleted file was recreated")?;
            assert_eq!(error.kind(), io::ErrorKind::NotFound);
        } else {
            assert_eq!(fs::read(&item.path)?, b"external");
        }
    }
    Ok(())
}
