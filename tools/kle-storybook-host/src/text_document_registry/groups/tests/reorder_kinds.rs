use super::super::support::{Saved, capture};
use super::{
    TestResult, TextDocumentRegistry, TextReorderOutcome, TextTabGroup, TextTabGroups, disk,
    fixture, intent, layout, value, with_fs,
};
use std::path::Path;

fn check_kind(root: &Path, raw: &str, pinned: bool, to: usize) -> TestResult {
    for input in [None, Some(None), Some(Some("h"))] {
        let (mut registry, paths) = fixture(root)?;
        registry.records[0].raw_path = raw.into();
        registry.records[0].is_pinned = pinned;
        let saved = capture(&registry)?;
        let mut groups = TextTabGroups::new(vec![
            value("g", &[raw]),
            value("h", &["C"]),
            value("e", &[]),
        ]);
        let result = groups.reorder_document(&mut registry, 0, to, intent(input))?;
        let demo_move = raw == "Katana://Demo/a.md" && to == 4;
        assert_eq!(groups.groups(), kind_groups(raw, pinned, input, demo_move));
        assert_kind_layout(&registry, &saved, to, pinned, demo_move)?;
        assert_outcome(result, to, demo_move);
        groups.cleanup_empty_groups(&registry);
        assert_eq!(groups.groups(), kind_clean(raw, pinned, input, demo_move));
        disk(&paths)?;
    }
    Ok(())
}

fn assert_outcome(result: TextReorderOutcome, to: usize, demo: bool) {
    assert_eq!(
        result,
        if demo {
            TextReorderOutcome::DemoMoveSkipped
        } else if to == 0 {
            TextReorderOutcome::SamePositionProcessed
        } else {
            TextReorderOutcome::MoveProcessed
        }
    );
}

fn kind_groups(
    raw: &str,
    pinned: bool,
    input: Option<Option<&str>>,
    demo: bool,
) -> Vec<TextTabGroup> {
    if input.is_none() || demo {
        vec![value("g", &[raw]), value("h", &["C"]), value("e", &[])]
    } else if input == Some(Some("h")) && !pinned && matches!(raw, "A" | "katana://Demo/a.md") {
        vec![value("g", &[]), value("h", &["C", raw]), value("e", &[])]
    } else {
        vec![value("g", &[]), value("h", &["C"]), value("e", &[])]
    }
}

fn kind_clean(
    raw: &str,
    pinned: bool,
    input: Option<Option<&str>>,
    demo: bool,
) -> Vec<TextTabGroup> {
    if input.is_none() || demo {
        vec![value("g", &[raw]), value("h", &["C"])]
    } else if input == Some(Some("h")) && !pinned && matches!(raw, "A" | "katana://Demo/a.md") {
        vec![value("h", &["C", raw])]
    } else {
        vec![value("h", &["C"])]
    }
}

fn assert_kind_layout(
    registry: &TextDocumentRegistry,
    saved: &[Saved],
    to: usize,
    pinned: bool,
    demo: bool,
) -> TestResult {
    if to == 0 || pinned || demo {
        layout(registry, saved, &[0, 1, 2, 3], Some(1))?;
    } else {
        layout(registry, saved, &[1, 2, 3, 0], Some(0))?;
    }
    Ok(())
}

#[test]
fn demo_virtual_raw_prefix_pin_and_three_intents() -> TestResult {
    with_fs(|root| {
        for raw in [
            "A",
            "Katana://Welcome.md",
            "Katana://Demo/a.md",
            "katana://Demo/a.md",
            "Katana://demo/a.md",
            "Katana://Demo",
        ] {
            for pinned in [false, true] {
                for to in [0, 4] {
                    check_kind(root, raw, pinned, to)?;
                }
            }
        }
        Ok(())
    })
}

#[test]
fn demo_move_keeps_unsorted_pins_but_same_position_sorts() -> TestResult {
    with_fs(|root| {
        for (to, slots, active) in [(4, [0, 1, 2, 3], Some(0)), (0, [1, 0, 2, 3], Some(1))] {
            let (mut registry, paths) = fixture(root)?;
            registry.records[0].raw_path = "Katana://Demo/a.md".into();
            registry.records[1].is_pinned = true;
            registry.active = Some(0);
            let saved = capture(&registry)?;
            let result = TextTabGroups::new(vec![]).reorder_document(&mut registry, 0, to, None)?;
            assert_outcome(result, to, to == 4);
            layout(&registry, &saved, &slots, active)?;
            disk(&paths)?;
        }
        Ok(())
    })
}
