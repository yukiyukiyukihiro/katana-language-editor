use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_test_graph::{
    WorkflowFixtureDocument, WorkflowGraphFixture,
};

#[test]
fn host_effect_rejects_job_inherited_nonexecuting_shell() -> Result<(), String> {
    reject_inherited_shell(
        "        working-directory: katana-language-editor\n",
        "        working-directory: katana-language-editor\n        shell: bash -c true\n",
    )
}

#[test]
fn host_effect_rejects_workflow_inherited_nonexecuting_shell() -> Result<(), String> {
    reject_inherited_shell(
        "jobs:\n",
        "defaults:\n  run:\n    shell: bash -c true\n\njobs:\n",
    )
}

fn reject_inherited_shell(needle: &str, replacement: &str) -> Result<(), String> {
    let mut fixture = WorkflowGraphFixture::active();
    fixture.assert_valid()?;
    ReleaseGateAudit::validate_source_closure_host_effect_contract(&fixture.graph())?;
    fixture.replace_expected(WorkflowFixtureDocument::HostEffect, needle, replacement, 1)?;
    match ReleaseGateAudit::validate_source_closure_host_effect_contract(&fixture.graph()) {
        Err(error) if error.contains("KLE Host Effect") && error.contains("defaults") => Ok(()),
        Err(error) => Err(format!(
            "expected inherited shell/defaults rejection, got {error}"
        )),
        Ok(()) => Err("Host Effect accepted a nonexecuting inherited shell".to_owned()),
    }
}
