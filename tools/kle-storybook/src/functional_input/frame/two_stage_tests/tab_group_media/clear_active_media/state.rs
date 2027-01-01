#![cfg(test)]

use super::super::{Fixture, TestResult, saved_session, tab_receipts};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use egui::accesskit::Role;
use serde_json::Value;
use std::collections::BTreeSet;

mod reopen;

pub(super) use reopen::assert_fresh_reopen;

pub(super) fn setup() -> TestResult<(Fixture, String, usize)> {
    let mut fixture = Fixture::new()?;
    let members = vec![
        fixture.root.join("document.md"),
        fixture.root.join("second.md"),
    ];
    let operation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        super::super::LABEL.into(),
        "#445566".into(),
        members.clone(),
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    let group = operation.outcome.group_id;
    fixture.host.input_events(Vec::new())?;
    assert_group_members_and_active(&fixture, &members)?;
    assert_document_bytes(&fixture)?;
    let before = tab_receipts(&fixture.host);
    Ok((fixture, group, before))
}

fn assert_group_members_and_active(
    fixture: &Fixture,
    members: &[std::path::PathBuf],
) -> TestResult {
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    assert!(view.raw_active_index.is_some());
    let active_path = saved_session(fixture)?
        .get("active_path")
        .and_then(Value::as_str)
        .ok_or("initial active path missing")?
        .to_owned();
    assert!(
        members
            .iter()
            .any(|path| path.to_string_lossy() == active_path)
    );
    let [group_view] = view.groups.groups() else {
        return Err("expected exactly one tab group".into());
    };
    let expected = members
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    assert_eq!(group_view.members, expected);
    Ok(())
}

pub(super) fn assert_no_members(frame: &crate::functional_input::ObservedFrame<()>) -> TestResult {
    let tree = frame.accesskit.as_ref().ok_or("frame has no AX tree")?;
    for label in ["document.md", "second.md"] {
        assert!(
            !tree
                .nodes
                .iter()
                .any(|(_, node)| node.label() == Some(label))
        );
    }
    Ok(())
}

pub(super) fn assert_group_header(
    frame: &crate::functional_input::ObservedFrame<()>,
) -> TestResult {
    let tree = frame.accesskit.as_ref().ok_or("frame has no AX tree")?;
    let headers = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.label() == Some(super::super::LABEL))
        .collect::<Vec<_>>();
    assert!(matches!(headers.as_slice(), [(_, node)] if node.role() == Role::Button));
    Ok(())
}

pub(super) fn assert_visible_members(
    frame: &crate::functional_input::ObservedFrame<()>,
) -> TestResult {
    let tree = frame.accesskit.as_ref().ok_or("frame has no AX tree")?;
    for label in ["document.md", "second.md"] {
        let members = tree
            .nodes
            .iter()
            .filter(|(_, node)| node.label() == Some(label))
            .collect::<Vec<_>>();
        assert_eq!(members.len(), 1);
        assert!(matches!(members[0].1.role(), Role::Label | Role::Button));
    }
    let labels = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            matches!(node.label(), Some("document.md" | "second.md")) && node.role() == Role::Label
        })
        .count();
    let buttons = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            matches!(node.label(), Some("document.md" | "second.md")) && node.role() == Role::Button
        })
        .count();
    assert_eq!((labels, buttons), (1, 1));
    Ok(())
}

pub(super) fn assert_persisted(fixture: &Fixture, group: &str) -> TestResult {
    let json = saved_session(fixture)?;
    assert!(json.get("active_path").is_some_and(Value::is_null));
    let groups = json["groups"].as_array().ok_or("groups missing")?;
    assert_eq!(groups.iter().filter(|item| item["id"] == group).count(), 1);
    assert!(
        groups
            .iter()
            .any(|item| item["id"] == group && item["collapsed"] == true)
    );
    assert_document_bytes(fixture)
}

pub(super) fn assert_document_bytes(fixture: &Fixture) -> TestResult {
    for (name, contents) in [
        ("document.md", ORIGINAL.as_bytes()),
        ("second.md", SECONDARY.as_bytes()),
    ] {
        assert_eq!(std::fs::read(fixture.root.join(name))?, contents);
    }
    Ok(())
}

pub(super) fn assert_unchanged_except_collapse_and_active(
    before: &Value,
    after: &Value,
    group: &str,
) -> TestResult {
    let mut expected = before.clone();
    expected["active_path"] = Value::Null;
    let groups = expected["groups"].as_array_mut().ok_or("groups missing")?;
    let [item] = groups.as_mut_slice() else {
        return Err("expected exactly one persisted group".into());
    };
    assert_eq!(item["id"], group);
    item["collapsed"] = Value::Bool(true);
    assert!(after.get("active_path").is_some_and(Value::is_null));
    assert_eq!(directories(&expected)?, directories(after)?);
    expected
        .as_object_mut()
        .ok_or("workspace snapshot is not an object")?
        .remove("expanded_directories");
    let mut actual = after.clone();
    actual
        .as_object_mut()
        .ok_or("workspace snapshot is not an object")?
        .remove("expanded_directories");
    assert_eq!(actual, expected);
    Ok(())
}

fn directories(snapshot: &Value) -> TestResult<BTreeSet<String>> {
    snapshot["expanded_directories"]
        .as_array()
        .ok_or("expanded directories missing")?
        .iter()
        .map(|directory| {
            directory
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| "expanded directory is not a string".into())
        })
        .collect()
}
