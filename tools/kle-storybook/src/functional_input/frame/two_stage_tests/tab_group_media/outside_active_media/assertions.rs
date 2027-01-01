use super::{TestResult, saved_session};
use serde_json::Value;

pub(super) fn assert_outside_active(
    fixture: &super::super::Fixture,
    group: &str,
    active_path: &std::path::Path,
    expected_index: Option<usize>,
    expected_session: &Value,
) -> TestResult<usize> {
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    let active_index = view.raw_active_index.ok_or("active index missing")?;
    assert!(expected_index.is_none_or(|expected| expected == active_index));
    assert!(matches!(
        &view.active,
        kle_storybook_host::ActiveDocumentView::Text { path, .. } if path == active_path
    ));
    let [tab_group] = view.groups.groups() else {
        return Err("expected exactly one tab group".into());
    };
    assert_eq!(tab_group.id, group);
    assert!(
        !tab_group
            .members
            .iter()
            .any(|member| member == active_path.to_string_lossy().as_ref())
    );
    drop(owner);

    assert_saved_outside_active(fixture, active_path, expected_session)?;
    Ok(active_index)
}

fn assert_saved_outside_active(
    fixture: &super::super::Fixture,
    active_path: &std::path::Path,
    expected_session: &Value,
) -> TestResult {
    let actual = saved_session(fixture)?;
    assert_eq!(actual["active_path"], serde_json::to_value(active_path)?);
    assert_eq!(actual["active_path"], expected_session["active_path"]);
    assert_eq!(
        std::fs::read(active_path)?,
        crate::functional_cases::SECONDARY.as_bytes()
    );
    Ok(())
}

pub(super) fn assert_collapsed(fixture: &super::super::Fixture, group: &str) -> TestResult {
    let session = saved_session(fixture)?;
    let groups = session["groups"].as_array().ok_or("groups missing")?;
    assert!(
        groups
            .iter()
            .any(|item| item["id"] == group && item["collapsed"] == true)
    );
    let owner = fixture.owner.try_borrow()?;
    assert!(owner.pending_group_popup_action().is_none());
    assert!(
        owner
            .view()
            .groups
            .groups()
            .iter()
            .any(|item| item.id == group && item.collapsed)
    );
    Ok(())
}
