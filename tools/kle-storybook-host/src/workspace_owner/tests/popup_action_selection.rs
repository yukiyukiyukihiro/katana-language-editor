mod owner;

use super::TestResult;
use crate::{GroupLifecycleAction as Action, GroupPopupActionSelection as Selection};

fn rename(id: &str, name: &str) -> Action {
    Action::Rename {
        id: id.into(),
        name: name.into(),
    }
}

fn recolor(id: &str, color_hex: &str) -> Action {
    Action::Recolor {
        id: id.into(),
        color_hex: color_hex.into(),
    }
}

#[test]
fn every_ordered_pair_uses_literal_priority_expectations() -> TestResult {
    let expected = [
        ["rename-last", "recolor-last", "ungroup-last", "close-last"],
        ["recolor", "recolor-last", "ungroup-last", "close-last"],
        ["ungroup", "ungroup", "ungroup-last", "close-last"],
        ["close", "close", "close", "close-last"],
    ];
    for (left, row) in expected.iter().enumerate() {
        for (right, expected) in row.iter().enumerate() {
            assert_pair(left, right, expected)?;
        }
    }
    Ok(())
}

fn assert_pair(left: usize, right: usize, expected: &str) -> TestResult {
    let mut selection = Selection::default();
    selection.select(action(left, "first"))?;
    selection.select(action(right, "last"))?;
    assert_eq!(selection.into_selected(), Some(expected_action(expected)));
    Ok(())
}

fn action(rank: usize, value: &str) -> Action {
    match rank {
        0 => rename("g", value),
        1 => recolor("g", value),
        2 => Action::Ungroup { id: value.into() },
        _ => Action::Close { id: value.into() },
    }
}

fn expected_action(expected: &str) -> Action {
    match expected {
        "rename-last" => rename("g", "last"),
        "recolor" => recolor("g", "first"),
        "recolor-last" => recolor("g", "last"),
        "ungroup" => Action::Ungroup { id: "first".into() },
        "ungroup-last" => Action::Ungroup { id: "last".into() },
        "close" => Action::Close { id: "first".into() },
        _ => Action::Close { id: "last".into() },
    }
}

#[test]
fn unsupported_actions_preserve_existing_selection() -> TestResult {
    let mut selection = Selection::default();
    selection.select(rename("g", "kept"))?;
    assert_unsupported(
        &mut selection,
        Action::RemoveMember {
            path: "member.md".into(),
        },
    )?;
    assert_unsupported(&mut selection, Action::ToggleCollapse { id: "g".into() })?;
    assert_eq!(selection.into_selected(), Some(rename("g", "kept")));
    Ok(())
}

fn assert_unsupported(selection: &mut Selection, action: Action) -> TestResult {
    let error = match selection.select(action.clone()) {
        Ok(()) => return Err("unsupported action was accepted".into()),
        Err(error) => error,
    };
    assert_eq!(error.0, action);
    assert_eq!(
        error.to_string(),
        "group action is not supported by popup selection"
    );
    let _: Box<dyn std::error::Error> = Box::new(error);
    Ok(())
}

#[test]
fn later_header_replaces_existing_candidate_and_only_one_action_is_selected() -> TestResult {
    let mut selection = Selection::default();
    selection.select(Action::Close { id: "first".into() })?;
    selection.select_header_collapse("second".into());
    selection.select_header_collapse("last".into());
    assert_eq!(
        selection.into_selected(),
        Some(Action::ToggleCollapse { id: "last".into() })
    );
    Ok(())
}

#[test]
fn popup_priority_is_preserved_after_header_candidate() -> TestResult {
    let mut selection = Selection::default();
    selection.select_header_collapse("g".into());
    selection.select(rename("g", "renamed"))?;
    selection.select(recolor("g", "#D94A4A"))?;
    selection.select(rename("g", "loses"))?;
    assert_eq!(selection.into_selected(), Some(recolor("g", "#D94A4A")));
    Ok(())
}
