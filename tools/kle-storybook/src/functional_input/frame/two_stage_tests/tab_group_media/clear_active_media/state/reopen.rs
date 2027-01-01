#![cfg(test)]

use super::super::{Fixture, TestResult, saved_session};
use super::{assert_document_bytes, assert_group_header};
use crate::functional_run::FunctionalRunState;
use crate::host_types::StorybookHost;
use serde_json::Value;

pub(in super::super) fn assert_fresh_reopen(fixture: &Fixture, group: &str) -> TestResult {
    let session = saved_session(fixture)?;
    let expected = expected_restore(&session, group)?;
    let mut reopened = StorybookHost::functional_workspace(&fixture.root)?;
    let frame = reopened.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    assert_group_header(&frame)?;
    assert_reopened_state(&reopened, group, &expected)?;
    assert_document_bytes(fixture)
}

fn expected_restore(session: &Value, group: &str) -> TestResult<(std::path::PathBuf, Vec<String>)> {
    let first = session["tabs"][0]["path"]
        .as_str()
        .ok_or("first saved tab path missing")?;
    let groups = session["groups"].as_array().ok_or("groups missing")?;
    let saved = groups
        .iter()
        .find(|saved| saved["id"] == group)
        .ok_or("saved group missing")?;
    let members = saved["members"]
        .as_array()
        .ok_or("saved group members missing")?
        .iter()
        .map(|member| {
            member
                .as_str()
                .map(str::to_owned)
                .ok_or("invalid group member".into())
        })
        .collect::<TestResult<Vec<_>>>()?;
    Ok((first.into(), members))
}

fn assert_reopened_state(
    reopened: &StorybookHost,
    group: &str,
    expected: &(std::path::PathBuf, Vec<String>),
) -> TestResult {
    let workspace = reopened
        .workspace
        .as_ref()
        .ok_or("reopened workspace missing")?;
    let owner = workspace.owner.try_borrow()?;
    let view = owner.view();
    assert_eq!(view.raw_active_index, Some(0));
    assert!(
        matches!(view.active, kle_storybook_host::ActiveDocumentView::Text { ref path, .. }
        if path == &expected.0)
    );
    let [restored] = view.groups.groups() else {
        return Err("expected one persisted group".into());
    };
    assert_eq!(restored.id, group);
    assert!(restored.collapsed);
    assert_eq!(restored.members, expected.1);
    Ok(())
}
