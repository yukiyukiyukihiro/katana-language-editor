use super::super::support::{assert_external, assert_layout, assert_queue, capture};
use super::{group_from_paths, open_four};
use crate::text_document_registry::tests::explicit_text;
use crate::text_document_registry::tests::{TestResult, with_fs};
use crate::{Activation, FunctionalEditorHost, TextDocumentRegistry, TextTabGroups};
use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

#[test]
fn public_pin_close_and_two_restores_follow_literal_r5_order() -> TestResult {
    with_fs(|root| {
        let (mut registry, paths) = open_four(root)?;
        registry.activate_text(&paths[1], false)?;
        let original = capture(&registry)?;
        assert_eq!(registry.toggle_pin(3), Some(true));
        assert_order(&registry, &paths, &[3, 0, 1, 2], Some(2));
        let closed_b = explicit_text(&registry.records[2])?.clone();
        let closed_d = explicit_text(&registry.records[0])?.clone();
        let saved = capture(&registry)?;
        let stale = group_from_paths("other", &[paths[3].clone(), paths[1].clone()]);
        let empty = group_from_paths("empty", &[]);
        let mut groups = TextTabGroups::new(vec![
            group_from_paths("g", &[paths[3].clone(), paths[1].clone()]),
            stale.clone(),
            empty.clone(),
        ]);
        groups.close_group("g", &mut registry);
        assert_layout(&registry, &saved, &[1, 3], Some(1))?;
        assert_queue(
            &registry,
            &[(paths[3].clone(), true), (paths[1].clone(), false)],
        );
        restore_twice(&mut registry, &paths, &closed_b, &closed_d)?;
        assert_external(&saved);
        assert_external(&original);
        assert_eq!(groups.groups(), &[stale, empty]);
        Ok(())
    })
}

fn restore_twice(
    registry: &mut TextDocumentRegistry,
    paths: &[PathBuf],
    closed_b: &FunctionalEditorHost,
    closed_d: &FunctionalEditorHost,
) -> TestResult {
    let retained = [
        explicit_text(&registry.records[0])?.clone(),
        explicit_text(&registry.records[1])?.clone(),
    ];
    assert_eq!(registry.restore_last_text(false)?, Some(Activation::Opened));
    assert_order(registry, paths, &[0, 2, 1], Some(2));
    assert_queue(registry, &[(paths[3].clone(), true)]);
    assert_new(explicit_text(&registry.records[2])?, closed_b, "b");
    assert_retained(registry, &retained, &[0, 1])?;
    assert_pins(registry, &[false, false, false]);
    assert_eq!(registry.restore_last_text(false)?, Some(Activation::Opened));
    assert_order(registry, paths, &[3, 0, 2, 1], Some(0));
    assert_queue(registry, &[]);
    assert_new(explicit_text(&registry.records[0])?, closed_d, "d");
    assert_retained(registry, &retained, &[1, 2])?;
    assert_pins(registry, &[true, false, false, false]);
    Ok(())
}

fn assert_retained(
    registry: &TextDocumentRegistry,
    hosts: &[FunctionalEditorHost],
    slots: &[usize],
) -> TestResult {
    for (host, slot) in hosts.iter().zip(slots) {
        let actual = explicit_text(&registry.records[*slot])?;
        assert!(Rc::ptr_eq(&host.shared(), &actual.shared()));
        assert!(Rc::ptr_eq(
            &host.effect_error_slot(),
            &actual.effect_error_slot()
        ));
        assert_eq!(host.state(), actual.state());
        assert_eq!(host.last_effect_error(), actual.last_effect_error());
    }
    Ok(())
}

fn assert_pins(registry: &TextDocumentRegistry, pins: &[bool]) {
    assert_eq!(
        registry
            .records
            .iter()
            .map(|r| r.is_pinned)
            .collect::<Vec<_>>(),
        pins
    );
}

fn assert_order(
    registry: &TextDocumentRegistry,
    paths: &[PathBuf],
    slots: &[usize],
    active: Option<usize>,
) {
    assert_eq!(registry.active, active);
    assert_eq!(
        registry.paths().map(Path::as_os_str).collect::<Vec<_>>(),
        slots
            .iter()
            .map(|slot| paths[*slot].as_os_str())
            .collect::<Vec<_>>()
    );
}

fn assert_new(new: &FunctionalEditorHost, old: &FunctionalEditorHost, text: &str) {
    assert!(!Rc::ptr_eq(&new.shared(), &old.shared()));
    assert!(!Rc::ptr_eq(
        &new.effect_error_slot(),
        &old.effect_error_slot()
    ));
    assert_eq!(new.state().text, text);
    assert_eq!((new.state().undo_len, new.state().redo_len), (0, 0));
    assert!(!new.state().dirty);
}
