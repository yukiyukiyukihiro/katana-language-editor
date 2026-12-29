use super::{WorkflowFixtureDocument, WorkflowGraphFixture};
use crate::release_gate::ReleaseGateAudit;

pub(super) fn assert_error_contains(
    result: Result<(), String>,
    expected: &str,
) -> Result<(), String> {
    match result {
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) if error.contains(expected) => Ok(()),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

pub(super) fn workflow_fixture() -> Result<WorkflowGraphFixture, String> {
    let fixture = WorkflowGraphFixture::active();
    fixture.assert_valid()?;
    Ok(fixture)
}

pub(super) fn validate(fixture: &WorkflowGraphFixture) -> Result<(), String> {
    ReleaseGateAudit::validate_source_closure_workflow_graph(&fixture.graph())
}

pub(super) fn replace_existing_kuc_checkouts(
    fixture: &mut WorkflowGraphFixture,
    needle: &str,
    replacement: &str,
) -> Result<(), String> {
    const GENERATION_CHECKOUTS: usize = 2;
    const CONSUMER_CHECKOUTS: usize = 3;
    fixture.replace_expected(
        WorkflowFixtureDocument::Generation,
        needle,
        replacement,
        GENERATION_CHECKOUTS,
    )?;
    fixture.replace_expected(
        WorkflowFixtureDocument::Consumer,
        needle,
        replacement,
        CONSUMER_CHECKOUTS,
    )
}

pub(super) fn expected_kuc_ref() -> Result<String, String> {
    let manifest: toml::Value = toml::from_str(crate::release_gate_sources::WORKSPACE_MANIFEST)
        .map_err(|error| error.to_string())?;
    let version = manifest
        .get("workspace")
        .and_then(|value| value.get("dependencies"))
        .and_then(|value| value.get("katana-ui-core"))
        .and_then(|value| value.get("version"))
        .and_then(toml::Value::as_str)
        .ok_or("fixture requires a KUC version")?;
    let exact_version = version
        .strip_prefix('=')
        .ok_or("KUC must be exact-pinned")?;
    Ok(format!("ref: v{exact_version}"))
}
