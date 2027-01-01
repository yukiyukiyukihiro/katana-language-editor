use super::super::{Fixture, TestResult, saved_session, tab_receipts};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use serde_json::Value;

pub(super) fn setup(fixture: &mut Fixture) -> TestResult<(String, String, usize)> {
    std::fs::write(fixture.root.join("third.md"), b"third transfer target\n")?;
    let source = create_group(fixture, "Drag source", vec![fixture.root.join("second.md")])?;
    let target = create_group(
        fixture,
        "Drop target",
        vec![
            fixture.root.join("document.md"),
            fixture.root.join("third.md"),
        ],
    )?;
    fixture.host.input_events(Vec::new())?;
    let owner = fixture.owner.try_borrow()?;
    let [first, second] = owner.view().groups.groups() else {
        return Err("expected exactly two tab groups".into());
    };
    assert_eq!(first.id, source);
    assert_eq!(second.id, target);
    drop(owner);
    Ok((source, target, tab_receipts(&fixture.host)))
}

fn create_group(
    fixture: &mut Fixture,
    name: &str,
    paths: Vec<std::path::PathBuf>,
) -> TestResult<String> {
    let operation = fixture.owner.try_borrow_mut()?.create_group_and_open(
        name.into(),
        super::super::FIXTURE_COLOR.into(),
        paths,
    )?;
    operation.binding_epoch?;
    operation.outcome.dispatch.save_before_open?;
    Ok(operation.outcome.group_id)
}

pub(super) fn assert_membership(
    fixture: &Fixture,
    source: &str,
    target: &str,
    transferred: bool,
    expected_session: &Value,
) -> TestResult {
    let groups = fixture.owner.try_borrow()?.view().groups.groups().to_vec();
    let path = |name: &str| fixture.root.join(name).display().to_string();
    let mut expected = vec![path("document.md"), path("third.md")];
    if transferred {
        expected.push(path("second.md"));
        assert_eq!(groups.len(), 1);
    } else {
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].id, source);
        assert_eq!(groups[0].members, [path("second.md")]);
    }
    let destination = groups.last().ok_or("destination missing")?;
    assert_eq!(destination.id, target);
    assert_eq!(destination.members, expected);
    let session = saved_session(fixture)?;
    assert_eq!(session["groups"], serde_json::to_value(groups)?);
    assert_eq!(session["active_path"], expected_session["active_path"]);
    assert_eq!(session["tabs"], expected_session["tabs"]);
    Ok(())
}

pub(super) fn assert_persisted_membership(
    fixture: &Fixture,
    initial: &Value,
    source: &str,
    target: &str,
) -> TestResult {
    let saved = saved_session(fixture)?;
    assert_ne!(saved["groups"], initial["groups"]);
    assert_eq!(saved["active_path"], initial["active_path"]);
    assert_membership(fixture, source, target, true, initial)
}

pub(super) fn saved_groups(fixture: &Fixture) -> TestResult<Value> {
    Ok(saved_session(fixture)?["groups"].clone())
}

pub(super) fn assert_unchanged_documents(fixture: &Fixture) -> TestResult {
    assert_eq!(
        std::fs::read(fixture.root.join("document.md"))?,
        ORIGINAL.as_bytes()
    );
    assert_eq!(
        std::fs::read(fixture.root.join("second.md"))?,
        SECONDARY.as_bytes()
    );
    assert_eq!(
        std::fs::read(fixture.root.join("third.md"))?,
        b"third transfer target\n"
    );
    Ok(())
}
