#![cfg(test)]

use super::{Fixture, GROUP, TestResult, evidence};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use kle_storybook_host::{ActiveDocumentView, SelectionIntent};
use serde_json::Value;

pub(super) fn fixture(grouped: bool) -> TestResult<Fixture> {
    let mut fixture = Fixture::new()?;
    if grouped {
        create_leading_group(&mut fixture)?;
    }
    let appended = fixture
        .owner
        .try_borrow_mut()?
        .select_document(&fixture.root.join("second.md"), SelectionIntent::Background)?;
    appended.binding_epoch?;
    assert!(
        !appended
            .outcome
            .append_save
            .ok_or("neighbor append not saved")??
            .has_failed()
    );
    fixture.host.input_events(Vec::new())?;
    Ok(fixture)
}

pub(super) fn same_group_fixture() -> TestResult<(Fixture, String)> {
    let mut fixture = Fixture::new()?;
    let first = fixture.root.join("document.md");
    let second = fixture.root.join("second.md");
    let creation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        GROUP.into(),
        super::super::FIXTURE_COLOR.into(),
        vec![first, second],
    )?;
    creation.binding_epoch?;
    assert!(!creation.outcome.dispatch.save_before_open?.has_failed());
    fixture.host.input_events(Vec::new())?;
    let group_id = creation.outcome.group_id;
    assert_same_group(&fixture, &group_id)?;
    Ok((fixture, group_id))
}

pub(super) fn assert_same_group(fixture: &Fixture, group_id: &str) -> TestResult {
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    let [group] = view.groups.groups() else {
        return Err("expected only the source group".into());
    };
    assert_eq!(group.id, group_id);
    assert_eq!(group.name, GROUP);
    assert!(!group.collapsed);
    assert_eq!(
        group.members,
        [
            fixture.root.join("document.md").display().to_string(),
            fixture.root.join("second.md").display().to_string(),
        ]
    );
    assert_eq!(
        view.documents
            .iter()
            .map(|document| document.path.clone())
            .collect::<Vec<_>>(),
        [
            fixture.root.join("document.md"),
            fixture.root.join("second.md")
        ]
    );
    Ok(())
}

fn create_leading_group(fixture: &mut Fixture) -> TestResult {
    let document = fixture.root.join("document.md");
    let creation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        GROUP.into(),
        super::super::FIXTURE_COLOR.into(),
        vec![document.clone()],
    )?;
    creation.binding_epoch?;
    assert!(!creation.outcome.dispatch.save_before_open?.has_failed());
    fixture.host.input_events(Vec::new())?;
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    let [group] = view.groups.groups() else {
        return Err("expected only the source group".into());
    };
    assert_eq!(group.id, creation.outcome.group_id);
    assert!(!group.collapsed);
    assert_eq!(group.members, [document.display().to_string()]);
    Ok(())
}

pub(super) fn assert_unchanged_documents(fixture: &Fixture, initial: &[u8]) -> TestResult {
    let before: Value = serde_json::from_slice(initial)?;
    let after: Value = serde_json::from_slice(&evidence::checked_saved_session_bytes(fixture)?)?;
    assert_eq!(after["tabs"], before["tabs"]);
    assert_eq!(after["active_path"], before["active_path"]);
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    let first = fixture.root.join("document.md");
    let second = fixture.root.join("second.md");
    let [left, right] = view.documents.as_slice() else {
        return Err("expected two documents in the workspace".into());
    };
    assert_eq!((&left.path, &right.path), (&first, &second));
    assert_eq!(view.raw_active_index, Some(0));
    let ActiveDocumentView::Text { path, state } = view.active else {
        return Err("expected active text document".into());
    };
    assert_eq!(path, first);
    assert_eq!(state.text, ORIGINAL);
    assert_eq!(std::fs::read(first)?, ORIGINAL.as_bytes());
    assert_eq!(std::fs::read(second)?, SECONDARY.as_bytes());
    Ok(())
}
