use super::{SavedRegistry, assert_raw_paths, value};
use crate::text_document_registry::RecordContent;
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::{
    Record,
    tests::{TestResult, with_fs, write},
};
use crate::{FunctionalEditorHost, TextDocumentRegistry, TextTabGroups};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

fn aliases(root: &Path) -> TestResult<(TextDocumentRegistry, PathBuf, PathBuf)> {
    let plain = write(root, "a", b"alpha")?;
    let dot = root.join(".").join("a");
    let b = write(root, "b", b"beta")?;
    assert_eq!(plain, dot);
    assert_ne!(plain.as_os_str(), dot.as_os_str());
    assert_ne!(plain.to_string_lossy(), dot.to_string_lossy());
    let mut registry = TextDocumentRegistry::new();
    for path in [&plain, &dot, &b] {
        registry.records.push(Record::new(
            path.clone(),
            RecordContent::Text(FunctionalEditorHost::with_file(path, false)?),
            true,
        ));
    }
    for a in 0..3 {
        for b in (a + 1)..3 {
            assert!(!Rc::ptr_eq(
                &explicit_text(&registry.records[a])?.shared(),
                &explicit_text(&registry.records[b])?.shared()
            ));
            assert!(!Rc::ptr_eq(
                &explicit_text(&registry.records[a])?.effect_error_slot(),
                &explicit_text(&registry.records[b])?.effect_error_slot()
            ));
        }
    }
    Ok((registry, plain, dot))
}

fn check_first(root: &Path, active: Option<usize>, create: bool, id: &str) -> TestResult {
    let (mut registry, plain, dot) = aliases(root)?;
    registry.active = active;
    let saved = SavedRegistry::capture(&registry)?;
    let p = plain.to_string_lossy();
    let d = dot.to_string_lossy();
    let mut groups = TextTabGroups::new(vec![value("old", "old", "raw", true, &[&p, &d, &d])]);
    let x = root.join("x");
    let members = vec![dot.clone(), dot.clone(), x.clone(), x.clone()];
    let to_open = if create {
        groups
            .prepare_create("new".into(), "".into(), "c".into(), members, &mut registry)
            .to_open
    } else {
        groups.prepare_add(id, members, &mut registry)
    };
    assert_raw_paths(&to_open, &[x.clone(), x.clone()]);
    saved.assert_preserved(&registry, &[false, true, true])?;
    let expected = expected_first_groups(&p, &d, &x.to_string_lossy(), create, id);
    assert_eq!(groups.groups(), expected);
    Ok(())
}

fn expected_first_groups(
    p: &str,
    d: &str,
    x: &str,
    create: bool,
    id: &str,
) -> Vec<crate::TextTabGroup> {
    if create {
        vec![
            value("old", "old", "raw", true, &[p]),
            value("new", "", "c", false, &[d, d, x, x]),
        ]
    } else if id == "old" {
        vec![value("old", "old", "raw", true, &[p, d, d, x, x])]
    } else {
        vec![value("old", "old", "raw", true, &[p])]
    }
}

#[test]
fn first_path_equal_only_no_sort_no_active_correction_for_any_target() -> TestResult {
    with_fs(|root| {
        for active in [None, Some(1), Some(3), Some(usize::MAX)] {
            for (create, id) in [
                (true, "new"),
                (false, "old"),
                (false, "unknown"),
                (false, "demo"),
            ] {
                check_first(root, active, create, id)?;
            }
        }
        Ok(())
    })
}

#[test]
fn public_pin_sorted_order_stays_fixed_after_create_or_add_unpin() -> TestResult {
    with_fs(|root| {
        for create in [false, true] {
            check_public_pin(root, create)?;
        }
        Ok(())
    })
}

fn check_public_pin(root: &Path, create: bool) -> TestResult {
    let (mut registry, paths) = public_pin_fixture(root)?;
    let saved = SavedRegistry::capture(&registry)?;
    let mut groups = TextTabGroups::new(vec![]);
    let x = root.join("x");
    let members = vec![
        paths[3].clone(),
        paths[1].clone(),
        paths[1].clone(),
        x.clone(),
        x.clone(),
    ];
    let to_open = if create {
        groups
            .prepare_create("g".into(), "g".into(), "c".into(), members, &mut registry)
            .to_open
    } else {
        groups.prepare_add("unknown", members, &mut registry)
    };
    assert_raw_paths(&to_open, &[x.clone(), x]);
    saved.assert_preserved(&registry, &[false, false, false, false])?;
    Ok(())
}

fn public_pin_fixture(root: &Path) -> TestResult<(TextDocumentRegistry, Vec<PathBuf>)> {
    let (mut registry, paths) = super::super::close::open_four(root)?;
    registry.activate_text(&paths[1], false)?;
    assert_eq!(registry.toggle_pin(3), Some(true));
    assert_raw_paths(
        &registry.paths().map(Path::to_path_buf).collect::<Vec<_>>(),
        &[
            paths[3].clone(),
            paths[0].clone(),
            paths[1].clone(),
            paths[2].clone(),
        ],
    );
    assert_eq!(registry.active, Some(2));
    Ok((registry, paths))
}
