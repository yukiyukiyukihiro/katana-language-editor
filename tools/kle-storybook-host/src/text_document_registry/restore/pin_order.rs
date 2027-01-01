use super::super::{
    Activation, TestResult, TextDocumentRegistry, active, same_host, with_fs, write,
};
use super::support::{Retained, assert_queue, edited_history};
use crate::text_document_registry::tests::explicit_text;
use std::path::PathBuf;

const INITIAL_DOCUMENT_COUNT: usize = 4;
const FIRST_DOCUMENT_SLOT: usize = 0;
const THIRD_DOCUMENT_SLOT: usize = 2;
const FOURTH_DOCUMENT_SLOT: usize = 3;
const CLOSED_DOCUMENT_SLOT: usize = 4;
const DOCUMENT_PATH_COUNT: usize = 5;

fn seed_four_pins(root: &std::path::Path) -> TestResult<(TextDocumentRegistry, Vec<PathBuf>)> {
    let mut registry = TextDocumentRegistry::new();
    let mut paths = Vec::new();
    for name in ["P", "Q", "B", "C", "X"] {
        paths.push(write(root, &format!("{name}.md"), name.as_bytes())?);
    }
    for (index, path) in paths.iter().take(INITIAL_DOCUMENT_COUNT).enumerate() {
        registry.activate_text(path, index == FOURTH_DOCUMENT_SLOT)?;
        if index < 2 {
            registry.toggle_pin(index);
        }
    }
    edited_history(explicit_text(&registry.records[FIRST_DOCUMENT_SLOT])?)?;
    edited_history(explicit_text(&registry.records[THIRD_DOCUMENT_SLOT])?)?;
    Ok((registry, paths))
}

fn path_names(registry: &TextDocumentRegistry) -> TestResult<Vec<String>> {
    registry
        .paths()
        .map(|path| {
            path.file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| "expected UTF-8 test paths".into())
}

fn assert_existing_pin_restore(root: &std::path::Path, current: bool, saved: bool) -> TestResult {
    let (mut registry, paths) = seed_four_pins(root)?;
    if current {
        registry.toggle_pin(THIRD_DOCUMENT_SLOT);
    }
    registry.activate_text(&paths[CLOSED_DOCUMENT_SLOT], false)?;
    registry.force_close(CLOSED_DOCUMENT_SLOT);
    registry.push_recently_closed(paths[THIRD_DOCUMENT_SLOT].clone(), saved);
    let host = explicit_text(&registry.records[THIRD_DOCUMENT_SLOT])?.clone();
    let retained = Retained::capture(&registry)?;
    assert_eq!(registry.restore_last_text(false)?, Some(Activation::Reused));
    assert_eq!(registry.is_pinned(THIRD_DOCUMENT_SLOT), Some(saved));
    assert_eq!(
        path_names(&registry)?,
        ["P", "Q", "B", "C"].map(str::to_owned)
    );
    assert_eq!(
        registry.active_path(),
        Some(paths[THIRD_DOCUMENT_SLOT].as_path())
    );
    assert!(same_host(&host, active(&registry)?));
    assert_pins(&registry, [true, true, saved, false]);
    assert_queue(&registry, &[(paths[CLOSED_DOCUMENT_SLOT].clone(), false)]);
    for item in retained {
        item.assert_content(&registry)?;
    }
    Ok(())
}

fn assert_first_pin_restore(root: &std::path::Path, current: bool, saved: bool) -> TestResult {
    let (mut registry, paths) = seed_four_pins(root)?;
    let host = explicit_text(&registry.records[FIRST_DOCUMENT_SLOT])?.clone();
    if !current {
        registry.toggle_pin(FIRST_DOCUMENT_SLOT);
    }
    let retained = Retained::capture(&registry)?;
    registry.push_recently_closed(paths[0].clone(), saved);
    assert_eq!(registry.restore_last_text(true)?, Some(Activation::Reused));
    assert_first_layout(&registry, current, saved)?;
    assert_eq!(
        registry.active_path(),
        Some(paths[FIRST_DOCUMENT_SLOT].as_path())
    );
    assert!(same_host(&host, active(&registry)?));
    for item in retained {
        item.assert_content(&registry)?;
    }
    Ok(())
}

fn assert_first_layout(registry: &TextDocumentRegistry, current: bool, saved: bool) -> TestResult {
    let expected = if current && saved {
        ["P", "Q", "B", "C"]
    } else {
        ["Q", "P", "B", "C"]
    };
    assert_eq!(path_names(registry)?, expected);
    let pins = if current && saved {
        [true, true, false, false]
    } else {
        [true, saved, false, false]
    };
    assert_pins(registry, pins);
    assert_queue(registry, &[]);
    Ok(())
}

fn assert_pins(registry: &TextDocumentRegistry, pins: [bool; INITIAL_DOCUMENT_COUNT]) {
    assert_eq!(
        (0..INITIAL_DOCUMENT_COUNT)
            .map(|index| registry.is_pinned(index))
            .collect::<Vec<_>>(),
        pins.map(Some)
    );
}

#[test]
fn restore_assigns_pin_for_all_current_saved_combinations() -> TestResult {
    with_fs(|root| {
        for (current, saved) in [(false, false), (false, true), (true, false), (true, true)] {
            assert_existing_pin_restore(root, current, saved)?;
            assert_first_pin_restore(root, current, saved)?;
        }
        Ok(())
    })
}

fn assert_new_pin_restore(root: &std::path::Path, saved: bool) -> TestResult {
    let (mut registry, paths) = seed_four_pins(root)?;
    registry.activate_text(&paths[CLOSED_DOCUMENT_SLOT], false)?;
    registry.force_close(CLOSED_DOCUMENT_SLOT);
    registry.push_recently_closed(paths[CLOSED_DOCUMENT_SLOT].clone(), saved);
    let retained = Retained::capture(&registry)?;
    assert_eq!(registry.restore_last_text(false)?, Some(Activation::Opened));
    let expected = if saved {
        ["P", "Q", "X", "B", "C"]
    } else {
        ["P", "Q", "B", "C", "X"]
    };
    assert_eq!(path_names(&registry)?, expected);
    assert_eq!(
        registry.active_path(),
        Some(paths[CLOSED_DOCUMENT_SLOT].as_path())
    );
    assert_new_pins(&registry, saved);
    assert_queue(&registry, &[(paths[CLOSED_DOCUMENT_SLOT].clone(), false)]);
    for item in retained {
        item.assert_content(&registry)?;
    }
    Ok(())
}

fn assert_new_pins(registry: &TextDocumentRegistry, saved: bool) {
    let pins = if saved {
        [true, true, true, false, false]
    } else {
        [true, true, false, false, false]
    };
    assert_eq!(
        (0..DOCUMENT_PATH_COUNT)
            .map(|index| registry.is_pinned(index))
            .collect::<Vec<_>>(),
        pins.map(Some)
    );
}

#[test]
fn new_restored_document_joins_end_of_its_stable_pin_group() -> TestResult {
    with_fs(|root| {
        assert_new_pin_restore(root, true)?;
        assert_new_pin_restore(root, false)
    })
}
